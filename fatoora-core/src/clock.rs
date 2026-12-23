//! Current time for pre-sign certificate checks.
//!
//! Native builds read the system clock. WASM has no system clock: the host
//! supplies the time for the duration of a call through
//! [`with_host_time`](crate::host_clock::with_host_time).
use chrono::{DateTime, FixedOffset};

#[cfg(all(test, not(target_arch = "wasm32")))]
thread_local! {
    static TEST_NOW: std::cell::Cell<Option<DateTime<FixedOffset>>> = const { std::cell::Cell::new(None) };
}

/// Run `f` with the clock pinned to `now` (unit tests only).
#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) fn with_test_time<R>(now: DateTime<FixedOffset>, f: impl FnOnce() -> R) -> R {
    TEST_NOW.with(|cell| {
        let previous = cell.replace(Some(now));
        let result = f();
        cell.set(previous);
        result
    })
}

type Now = Result<DateTime<FixedOffset>, crate::invoice::sign::SigningError>;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn now() -> Now {
    #[cfg(test)]
    if let Some(now) = TEST_NOW.with(std::cell::Cell::get) {
        return Ok(now);
    }
    Ok(chrono::Utc::now().fixed_offset())
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn now() -> Now {
    host::NOW.with(std::cell::Cell::get).ok_or_else(|| {
        crate::invoice::sign::SigningError::InvalidInput(crate::Diagnostic::new(
            "no host clock: WASM signing requires the host to supply the current time",
        ))
    })
}

#[cfg(target_arch = "wasm32")]
pub(crate) mod host {
    use super::*;
    thread_local! {
        pub(crate) static NOW: std::cell::Cell<Option<DateTime<FixedOffset>>> = const { std::cell::Cell::new(None) };
    }
}
