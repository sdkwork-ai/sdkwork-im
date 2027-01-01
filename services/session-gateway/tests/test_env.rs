use std::sync::Mutex;

static TEST_ENV_LOCK: Mutex<()> = Mutex::new(());

/// Pins `SDKWORK_IM_ENVIRONMENT=dev` for integration tests that use dual-token
/// header fallback without an IAM database pool.
///
/// Call before building the app or spawning servers in session-gateway integration
/// tests that authenticate over HTTP/WebSocket without an IAM database pool.
pub struct DevTestEnvironment {
    _guard: std::sync::MutexGuard<'static, ()>,
}

pub fn dev_test_environment() -> DevTestEnvironment {
    // Recover a poisoned lock: one failing test must not cascade into every
    // other test in the binary reporting a lock error instead of its own
    // assertion.
    let guard = TEST_ENV_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    // SAFETY: integration tests run serially under the mutex guard.
    // The workspace lints deny `unsafe_code`; this reviewed process-identity
    // env-bootstrap site opts back in locally (deny is allow-overrideable).
    #[allow(unsafe_code)]
    unsafe {
        std::env::set_var("SDKWORK_IM_ENVIRONMENT", "dev");
        // Local dual-token fallback tests do not attach signed orchestration
        // headers; disable the signature gate for integration tests.
        std::env::set_var("SDKWORK_IM_APP_CONTEXT_REQUIRE_SIGNATURE", "false");
        // Raw JSON / key=value bearer forms are accepted only in dev/test
        // with an explicit opt-in (S1 fail-closed rule); integration tests
        // opt in explicitly.
        std::env::set_var("SDKWORK_IM_ALLOW_UNSIGNED_TOKENS", "true");
    }
    DevTestEnvironment { _guard: guard }
}
