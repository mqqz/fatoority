//! Current time for pre-sign certificate checks.
use crate::Timestamp;
use crate::invoice::sign::SigningError;

#[cfg(all(test, not(target_arch = "wasm32")))]
thread_local! {
    static TEST_NOW: std::cell::Cell<Option<Timestamp>> = const { std::cell::Cell::new(None) };
}

/// Run `f` with the clock pinned to `now` (unit tests only).
#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) fn with_test_time<R>(now: Timestamp, f: impl FnOnce() -> R) -> R {
    TEST_NOW.with(|cell| {
        let previous = cell.replace(Some(now));
        let result = f();
        cell.set(previous);
        result
    })
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn now() -> Result<Timestamp, SigningError> {
    #[cfg(test)]
    if let Some(now) = TEST_NOW.with(std::cell::Cell::get) {
        return Ok(now);
    }
    Ok(Timestamp::now())
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn now() -> Result<Timestamp, SigningError> {
    Err(SigningError::InvalidInput(crate::Diagnostic::new(
        "WebAssembly has no clock: give the signing time, as in `sign_at`",
    )))
}
