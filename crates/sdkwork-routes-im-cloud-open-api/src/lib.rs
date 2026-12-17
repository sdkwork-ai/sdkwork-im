//! IM Cloud Open API surface (`/im/v3/api/cloud`).
//!
//! - Server API under `/im/v3/api/cloud/**` authenticates an application
//!   server key.
//! - Client API under `/im/v3/api/cloud/client/**` authenticates an
//!   application user token.
//!
//! Both are mounted through the canonical SDKWork web interceptor pipeline.

mod auth;
mod handlers;
mod manifest;
mod paths;
mod web_bootstrap;

pub use manifest::{API_SURFACE, route_manifest};
pub use paths::PREFIX;

use axum::Router;
use im_cloud_service::CloudService;

/// Builds the public router for an explicitly provided service (tests and
/// embedded hosts).
pub fn build_public_app(service: CloudService) -> Router {
    let router = handlers::build_api_router(service.clone());
    web_bootstrap::wrap_router(service, router)
}

/// Awaits the process-shared database pool and builds the router from env.
pub async fn gateway_mount() -> Result<Router, String> {
    let service = CloudService::from_env()?;
    Ok(build_public_app(service))
}

pub fn gateway_mount_with_service(service: CloudService) -> Router {
    build_public_app(service)
}

pub fn gateway_route_manifest() -> sdkwork_web_core::HttpRouteManifest {
    route_manifest()
}
