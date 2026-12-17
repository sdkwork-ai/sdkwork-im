//! Canonical IM Cloud Backend API paths (`/backend/v3/api/admin/cloud`).

/// Mount root of the IM Cloud Backend API surface.
pub const PREFIX: &str = "/backend/v3/api/admin/cloud";

pub const APPLICATIONS: &str = "/backend/v3/api/admin/cloud/applications";
pub const APPLICATION: &str = "/backend/v3/api/admin/cloud/applications/{applicationId}";
pub const ENVIRONMENTS: &str =
    "/backend/v3/api/admin/cloud/applications/{applicationId}/environments";
pub const CREDENTIALS: &str =
    "/backend/v3/api/admin/cloud/applications/{applicationId}/environments/{environment}/credentials";
pub const CREDENTIAL_REVOKE: &str =
    "/backend/v3/api/admin/cloud/applications/{applicationId}/environments/{environment}/credentials/{credentialId}/revoke";
pub const CREDENTIAL_ROTATE: &str =
    "/backend/v3/api/admin/cloud/applications/{applicationId}/environments/{environment}/credentials/{credentialId}/rotate";
pub const USERS: &str =
    "/backend/v3/api/admin/cloud/applications/{applicationId}/environments/{environment}/users";
pub const USER: &str =
    "/backend/v3/api/admin/cloud/applications/{applicationId}/environments/{environment}/users/{userId}";
pub const USAGE: &str =
    "/backend/v3/api/admin/cloud/applications/{applicationId}/environments/{environment}/usage";
