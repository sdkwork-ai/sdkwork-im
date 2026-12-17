use axum::Router;
use im_cloud_service::CloudService;
use sdkwork_im_web_bootstrap::wrap_im_cloud_service_router_with_resolver;

use crate::auth::ImCloudOpenApiResolver;
use crate::manifest::route_manifest;

/// Wraps the IM Cloud Open API router with the standard SDKWork interceptor
/// pipeline and the application-credential resolver.
pub fn wrap_router(service: CloudService, router: Router) -> Router {
    let resolver = ImCloudOpenApiResolver::new(service);
    wrap_im_cloud_service_router_with_resolver(resolver, route_manifest(), router)
}
