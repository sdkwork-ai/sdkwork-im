//! Application-specific gateway bootstrap for sdkwork-im.
//! Mounts route crates through `gateway_mount` in standalone single-ingress mode.

use std::sync::Arc;

use audit_service::AuditRuntime;
use axum::Router;
use conversation_runtime::resolve_embedded_conversation_runtime;
use ops_service::OpsRuntime;
use portal_service::PortalRuntime;
use sdkwork_web_bootstrap::{
    ApiAssemblyContribution, CompositeReadinessCheck, ReadinessCheck, ReadinessFuture, WebModule,
};
use sdkwork_web_core::{DomainContextInjector, HttpRouteManifest};
use session_gateway::RealtimePlaneBootstrap;
use social_service::SocialRuntime;
use tokio::task::JoinHandle;

use crate::ops_realtime_wiring::{OpsRealtimeMirrorHandle, spawn_ops_realtime_mirror};
use crate::space_conversation_wiring::wire_space_conversation_binders;

/// Domain context injectors this owner contributes to a composed host
/// (`API_ASSEMBLY_SPEC.md` §4.1.1).
///
/// `ImAppContextInjector` is the only producer of `im_app_context::AppContext`,
/// and every IM HTTP handler extracts `Extension<AppContext>`. A composed host
/// (platform cloud gateway, IM standalone gateway) runs `ContextInjection` with
/// exactly the injectors declared here, then the module's own
/// `WebFrameworkLayer` short-circuits because the request is already
/// classified. An empty list therefore leaves every IM handler without its
/// extension and turns the whole `/im/v3/api/*` surface into 500/50001.
fn im_domain_context_injectors() -> Vec<Arc<dyn DomainContextInjector>> {
    vec![Arc::new(sdkwork_im_web_bootstrap::ImAppContextInjector)]
}

pub struct ApiAssembly {
    pub contribution: ApiAssemblyContribution,
    pub runtime: ApiAssemblyRuntime,
}

pub struct ApiAssemblyRuntime {
    pub social_runtime: Arc<SocialRuntime>,
    pub ops_runtime: Arc<OpsRuntime>,
    pub automation_runtime: Arc<automation_service::AutomationRuntime>,
    _background: ApiAssemblyBackground,
}

impl Drop for ApiAssemblyRuntime {
    fn drop(&mut self) {
        // JoinHandle fields detach on drop; abort them so embedded gateway
        // shutdown does not leak background workers. Handles with their own
        // Drop (retention scheduler, realtime mirror) stop themselves.
        for task in [
            self._background._social_shared_channel_sync.as_ref(),
            self._background._social_friend_request_expiration.as_ref(),
        ]
        .into_iter()
        .flatten()
        {
            task.abort();
        }
    }
}

struct ApiAssemblyBackground {
    _retention_scheduler: Option<im_adapters_postgres_journal::RetentionPurgeSchedulerHandle>,
    _social_shared_channel_sync: Option<JoinHandle<()>>,
    _social_friend_request_expiration: Option<JoinHandle<()>>,
    /// Keep postgres-backed handler state alive when router merge replaces route handlers.
    _social_postgres_state: Option<social_service::PostgresAppState>,
    _space_state: Option<space_service::http::AppState>,
    _ops_realtime_mirror: Option<OpsRealtimeMirrorHandle>,
}

#[derive(Clone)]
struct RealtimePlaneReadinessCheck {
    readiness: session_gateway::ServiceReadiness,
}

impl RealtimePlaneReadinessCheck {
    fn new(readiness: session_gateway::ServiceReadiness) -> Self {
        Self { readiness }
    }
}

impl ReadinessCheck for RealtimePlaneReadinessCheck {
    fn check(&self) -> ReadinessFuture<'_> {
        let readiness = self.readiness.clone();
        Box::pin(async move {
            if readiness.is_ready().await {
                Ok(())
            } else {
                Err("embedded realtime plane is unavailable or draining".to_owned())
            }
        })
    }
}

pub async fn assemble_api_router() -> Result<ApiAssembly, String> {
    assemble_api_router_with_realtime_bootstrap(None).await
}

pub async fn assemble_api_router_with_realtime_bootstrap(
    realtime_bootstrap: Option<&RealtimePlaneBootstrap>,
) -> Result<ApiAssembly, String> {
    sdkwork_im_database_pool::bootstrap_im_process_database_pools_from_env().await?;
    // Route crates wrapped below resolve their request context through the
    // process-shared IAM resolver cache; initialize it before composing any
    // route layer so production claim policy and signature verification are
    // present in the nested IM pipelines.
    let _ = sdkwork_im_web_bootstrap::shared_iam_web_request_context_resolver_from_env().await;

    let mut router = Router::new();
    let mut background = ApiAssemblyBackground {
        _retention_scheduler:
            im_adapters_postgres_journal::spawn_retention_purge_scheduler_from_env(),
        _social_shared_channel_sync: None,
        _social_friend_request_expiration: None,
        _social_postgres_state: None,
        _space_state: None,
        _ops_realtime_mirror: None,
    };

    let conversation_state =
        conversation_runtime::http::bootstrap_conversation_app_state_from_env()?;
    conversation_state
        .ensure_group_knowledgebase_outbox_relay_started()
        .await
        .map_err(|error| format!("group knowledgebase outbox relay readiness failed: {error}"))?;

    let social_runtime = social_service::build_social_runtime_from_env()?;
    background._social_shared_channel_sync =
        social_service::spawn_shared_channel_sync_stale_reclaim_scheduler_from_env(
            social_runtime.clone(),
        );
    background._social_friend_request_expiration =
        social_service::spawn_friend_request_expiration_scheduler_from_env(social_runtime.clone());

    let audit_runtime = Arc::new(AuditRuntime::from_env());
    let automation_runtime = automation_service::build_runtime_from_env()?;
    let notification_runtime = notification_service::build_runtime_from_env()?;
    let ops_runtime = Arc::new(match realtime_bootstrap {
        Some(bootstrap) => OpsRuntime::from_env_with_node_id(bootstrap.node_id.as_str()),
        None => OpsRuntime::from_env(),
    });
    let portal_runtime = Arc::new(PortalRuntime::new(
        ops_runtime.clone(),
        audit_runtime.clone(),
    ));
    let realtime_cluster = realtime_bootstrap
        .map(|bootstrap| bootstrap.assembly.realtime_cluster())
        .unwrap_or_else(|| Arc::new(session_gateway::RealtimeClusterBridge::default()));
    background._ops_realtime_mirror = realtime_bootstrap
        .map(|bootstrap| spawn_ops_realtime_mirror(ops_runtime.clone(), bootstrap));

    router = router.merge(
        sdkwork_routes_im_audit_backend_api::gateway_mount_with_runtime(audit_runtime.clone()),
    );
    router = router.merge(
        sdkwork_routes_im_automation_app_api::gateway_mount_with_runtime(
            automation_runtime.clone(),
        ),
    );
    router = router.merge(sdkwork_routes_im_calls_open_api::gateway_mount());
    router = router.merge(
        sdkwork_routes_im_chat_open_api::gateway_mount_with_state(conversation_state.clone())
            .await?,
    );
    router = router.merge(
        sdkwork_routes_im_knowledgebase_app_api::gateway_mount_with_state(conversation_state)
            .await?,
    );
    router = router.merge(
        sdkwork_routes_im_governance_backend_api::gateway_mount_with_automation_runtime_and_governance_sinks(
            automation_runtime.clone(),
            realtime_cluster,
            ops_runtime.clone(),
            audit_runtime,
        ),
    );
    router = router.merge(sdkwork_routes_im_media_app_api::gateway_mount());
    router = router.merge(
        sdkwork_routes_im_notification_app_api::gateway_mount_with_runtime(notification_runtime),
    );
    router = router
        .merge(sdkwork_routes_im_ops_backend_api::gateway_mount_with_runtime(ops_runtime.clone()));
    router =
        router.merge(sdkwork_routes_im_portal_app_api::gateway_mount_with_runtime(portal_runtime));
    router = router.merge(match realtime_bootstrap {
        Some(bootstrap) => {
            sdkwork_routes_im_realtime_open_api::build_public_app_with_realtime_bootstrap_from_env(
                bootstrap,
            )
            .await
        }
        None => sdkwork_routes_im_realtime_open_api::gateway_mount(),
    });
    router = router.merge(
        sdkwork_routes_im_social_backend_api::build_control_embedded_public_app(
            social_runtime.clone(),
        ),
    );

    let pool = resolve_embedded_social_postgres_pool()?;
    let social_state = social_service::app_state_from_postgres_pool(pool.clone()).await;
    let social_profile_store: Option<
        std::sync::Arc<dyn im_adapters_social_postgres::user_profile_store::UserProfileStore>,
    > = Some(social_state.user_profile_store.clone());
    router = router.merge(sdkwork_routes_im_social_open_api::build_runtime_public_app(
        social_runtime.clone(),
        social_profile_store,
    ));
    router = router.merge(sdkwork_routes_im_social_open_api::gateway_mount(
        social_state.clone(),
    ));
    background._social_postgres_state = Some(social_state);

    let mut space_state = space_service::app_state_from_postgres_pool(pool).await;
    if let Some(conversation_runtime) = resolve_embedded_conversation_runtime() {
        space_state = wire_space_conversation_binders(space_state, conversation_runtime);
    }
    router = router.merge(sdkwork_routes_im_space_open_api::gateway_mount(
        space_state.clone(),
    ));
    background._space_state = Some(space_state);

    router = router.merge(sdkwork_routes_im_stream_app_api::gateway_mount());

    // IM Cloud: application-scoped, multi-tenant communication surface.
    let cloud_service = im_cloud_service::CloudService::from_env()?;
    router = router.merge(
        sdkwork_routes_im_cloud_open_api::gateway_mount_with_service(cloud_service.clone()),
    );
    router = router.merge(
        sdkwork_routes_im_cloud_backend_api::gateway_mount_with_service(cloud_service),
    );

    let mut readiness_checks =
        vec![sdkwork_im_service_readiness::resolve_im_service_readiness_check().await];
    if let Some(bootstrap) = realtime_bootstrap {
        readiness_checks.push(Arc::new(RealtimePlaneReadinessCheck::new(
            bootstrap.assembly.readiness(),
        )));
    }
    // API_ASSEMBLY_SPEC.md §4.1.1: a contribution is router + route manifest +
    // OpenAPI + permission catalog + domain injectors + readiness. A composed
    // host runs these injectors itself and short-circuits the module layer once
    // it has classified the request, so declaring them here is what keeps
    // `Extension<AppContext>` available to every IM handler under composed
    // hosting (platform cloud gateway and the IM standalone gateway alike).
    // See `im_domain_context_injectors` for the failure mode this prevents.
    let contribution = ApiAssemblyContribution::from_manifest(
        "sdkwork-im",
        "SDKWork IM API",
        router,
        build_route_manifest(),
        im_domain_context_injectors(),
        Arc::new(CompositeReadinessCheck::new(readiness_checks)),
    )?;

    Ok(ApiAssembly {
        contribution,
        runtime: ApiAssemblyRuntime {
            social_runtime,
            ops_runtime,
            automation_runtime,
            _background: background,
        },
    })
}

fn build_route_manifest() -> HttpRouteManifest {
    let manifests = [
        sdkwork_routes_im_audit_backend_api::gateway_route_manifest(),
        sdkwork_routes_im_automation_app_api::gateway_route_manifest(),
        sdkwork_routes_im_calls_open_api::gateway_route_manifest(),
        sdkwork_routes_im_chat_open_api::gateway_route_manifest(),
        sdkwork_routes_im_governance_backend_api::gateway_route_manifest(),
        sdkwork_routes_im_knowledgebase_app_api::gateway_route_manifest(),
        sdkwork_routes_im_media_app_api::gateway_route_manifest(),
        sdkwork_routes_im_notification_app_api::gateway_route_manifest(),
        sdkwork_routes_im_ops_backend_api::gateway_route_manifest(),
        sdkwork_routes_im_portal_app_api::gateway_route_manifest(),
        sdkwork_routes_im_realtime_open_api::gateway_route_manifest(),
        sdkwork_routes_im_social_backend_api::gateway_route_manifest(),
        sdkwork_routes_im_social_open_api::gateway_route_manifest(),
        sdkwork_routes_im_space_open_api::gateway_route_manifest(),
        sdkwork_routes_im_stream_app_api::gateway_route_manifest(),
        sdkwork_routes_im_cloud_open_api::gateway_route_manifest(),
        sdkwork_routes_im_cloud_backend_api::gateway_route_manifest(),
    ];
    HttpRouteManifest::from_owned_routes(
        manifests
            .into_iter()
            .flat_map(|manifest| manifest.routes().to_vec())
            .collect(),
    )
}

fn resolve_embedded_social_postgres_pool()
-> Result<im_adapters_social_postgres::SocialPostgresPool, String> {
    sdkwork_im_database_pool::ensure_im_process_postgres_r2d2_pool()
        .map(im_adapters_social_postgres::SocialPostgresPool::new)
}

/// Canonical Web Module definition for this application
/// (API_ASSEMBLY_SPEC §4.1.1): the complete HTTP surface — every route,
/// manifest, and OpenAPI document of this owner — as one installable module.
pub async fn web_module() -> Result<WebModule, String> {
    Ok(WebModule::from_contribution(
        assemble_api_router().await?.contribution,
    ))
}

/// Installs the IM Web Module onto an explicit realtime plane and hands the
/// retained assembly runtime back to the host (platform gateways,
/// API_ASSEMBLY_SPEC §4.1.1).
///
/// The module owns the complete route definition; the runtime is transferred
/// because IM background workers must be aborted when the host shuts down.
/// Pass `None` to embed the in-memory default plane.
pub async fn web_module_with_realtime_bootstrap(
    realtime_bootstrap: Option<&RealtimePlaneBootstrap>,
) -> Result<(WebModule, ApiAssemblyRuntime), String> {
    let assembly = assemble_api_router_with_realtime_bootstrap(realtime_bootstrap).await?;
    Ok((
        WebModule::from_contribution(assembly.contribution),
        assembly.runtime,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_manifest_builds_an_indivisible_contract() {
        let contribution = ApiAssemblyContribution::from_manifest(
            "sdkwork-im",
            "SDKWork IM API",
            Router::new(),
            build_route_manifest(),
            Vec::new(),
            Arc::new(sdkwork_web_bootstrap::AlwaysReady),
        )
        .expect("IM route manifest must produce aligned OpenAPI and permissions");

        assert!(!contribution.route_manifest.routes().is_empty());
        assert_eq!(
            contribution.permission_catalog,
            sdkwork_web_bootstrap::permission_catalog(contribution.route_manifest.routes()),
        );
    }

    /// Guards `API_ASSEMBLY_SPEC.md` §4.1.1. A composed host
    /// (`ComposedApiAssembly::into_hosted`) runs `ContextInjection` with exactly
    /// the injectors a contribution declares, and the module's own
    /// `WebFrameworkLayer` is short-circuited once the host has classified the
    /// request. `AppContext` is produced only by `ImAppContextInjector` and every
    /// IM handler extracts `Extension<AppContext>`, so an empty injector list is
    /// a whole-surface outage: 500 / 50001 "An internal error occurred" on
    /// `/im/v3/api/*` and the IM app-api routes.
    #[test]
    fn contribution_declares_the_im_domain_context_injector() {
        let injectors = im_domain_context_injectors();
        assert!(
            !injectors.is_empty(),
            "the sdkwork-im contribution must declare ImAppContextInjector; an empty list \
             leaves every IM handler without Extension<AppContext> under composed hosting",
        );

        let contribution = ApiAssemblyContribution::from_manifest(
            "sdkwork-im",
            "SDKWork IM API",
            Router::new(),
            build_route_manifest(),
            injectors,
            Arc::new(sdkwork_web_bootstrap::AlwaysReady),
        )
        .expect("IM route manifest must produce aligned OpenAPI and permissions");

        assert_eq!(
            contribution.domain_context_injectors.len(),
            1,
            "from_manifest must carry the IM domain context injector into the contribution",
        );
    }
}
