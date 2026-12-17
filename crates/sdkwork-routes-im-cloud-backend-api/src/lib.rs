//! IM Cloud Backend API surface (`/backend/v3/api/cloud`).
//!
//! Developer-console operations authenticated by the SDKWork IAM dual token
//! context. Application keys and application user tokens never authenticate
//! this surface.

mod handlers;
mod manifest;
mod paths;
mod web_bootstrap;

pub use manifest::{API_SURFACE, route_manifest};
pub use paths::PREFIX;

use axum::Router;
use im_cloud_service::CloudService;

/// Builds the public router for an explicitly provided service.
pub fn build_public_app(service: CloudService) -> Router {
    web_bootstrap::wrap_router(handlers::build_api_router(service))
}

/// Builds the router from the process-shared database pool.
pub fn gateway_mount() -> Result<Router, String> {
    let service = CloudService::from_env()?;
    Ok(build_public_app(service))
}

pub fn gateway_mount_with_service(service: CloudService) -> Router {
    build_public_app(service)
}

pub fn gateway_route_manifest() -> sdkwork_web_core::HttpRouteManifest {
    route_manifest()
}
