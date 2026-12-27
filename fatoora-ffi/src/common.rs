//! Diplomat invoice bindings. Core types remain independent of the binding framework.
use fatoora_core::invoice::validation::IssuanceValidationError;

struct ErrorData {
    code: i32,
    message: String,
    details: String,
    /// Set if the checks before issuance ran and found an error.
    issuance: Option<IssuanceValidationError>,
    /// What the details say about a request, for the languages without a JSON parser.
    request: RequestError,
}

#[derive(Default)]
struct RequestError {
    http_status: Option<u16>,
    is_transient: bool,
    is_unsent: bool,
    should_resend_to_confirm: bool,
    retry_after_seconds: Option<u32>,
    is_clearance_disabled: bool,
    outcome: Option<fatoora_core::api::InvoiceOutcome>,
}

impl From<&fatoora_core::Error> for RequestError {
    fn from(error: &fatoora_core::Error) -> Self {
        let fatoora_core::Error::Api(error) = error else {
            return Self::default();
        };
        let seconds = |wait: std::time::Duration| u32::try_from(wait.as_secs()).unwrap_or(u32::MAX);
        Self {
            http_status: error.http_status(),
            is_transient: error.is_transient(),
            is_unsent: error.is_unsent(),
            should_resend_to_confirm: error.should_resend_to_confirm(),
            retry_after_seconds: error.retry_after().map(seconds),
            is_clearance_disabled: matches!(
                error,
                fatoora_core::api::ZatcaError::ClearanceDisabled(_)
            ),
            outcome: error.outcome(),
        }
    }
}

pub(crate) fn core_error(error: impl Into<fatoora_core::Error>) -> Box<ffi::BindingError> {
    let error = error.into();
    Box::new(ffi::BindingError(ErrorData {
        code: error.kind() as i32,
        message: error.to_string(),
        details: error.details_json(),
        request: RequestError::from(&error),
        issuance: match error {
            fatoora_core::Error::IssuanceValidation(
                error @ IssuanceValidationError::Invalid { .. },
            ) => Some(error),
            _ => None,
        },
    }))
}

pub(crate) fn context_error(
    error: impl Into<fatoora_core::Error>,
    context: &str,
) -> Box<ffi::BindingError> {
    let mut error = core_error(error);
    error.0.message = format!("{context}: {}", error.0.message);
    error
}
pub(crate) fn local_error(code: i32, message: &str) -> Box<ffi::BindingError> {
    Box::new(ffi::BindingError(ErrorData {
        code,
        message: message.into(),
        details: "{\"type\":\"binding_error\"}".into(),
        issuance: None,
        request: RequestError::default(),
    }))
}

/// Marks an error in the input of a request, found before anything is sent.
///
/// Other errors stay unmarked, also those that can only come from local data: a caller can
/// meet them after a request, for example when it reads the answer.
pub(crate) fn unsent(mut error: Box<ffi::BindingError>) -> Box<ffi::BindingError> {
    error.0.request.is_unsent = true;
    error.0.details = "{\"type\":\"binding_error\",\"unsent\":true}".into();
    error
}

/// Write a core value as JSON for `read_json` in the same library version.
pub(crate) fn write_json(
    value: &impl serde::Serialize,
    out: &mut diplomat_runtime::DiplomatWrite,
) -> Result<(), Box<ffi::BindingError>> {
    let json = serde_json::to_string(value).map_err(|e| local_error(9, &e.to_string()))?;
    write(json, out)
}

pub(crate) fn read_json<T: serde::de::DeserializeOwned>(
    json: &diplomat_runtime::DiplomatStr,
) -> Result<T, Box<ffi::BindingError>> {
    serde_json::from_str(text(json)?).map_err(|e| local_error(1, &format!("invalid state: {e}")))
}

pub(crate) fn text(bytes: &diplomat_runtime::DiplomatStr) -> Result<&str, Box<ffi::BindingError>> {
    let value =
        std::str::from_utf8(bytes).map_err(|_| local_error(1, "text must be valid UTF-8"))?;
    if value.contains('\0') {
        return Err(local_error(1, "text must not contain NUL"));
    }
    Ok(value)
}
pub(crate) fn optional_text(
    bytes: Option<&diplomat_runtime::DiplomatStr>,
) -> Result<Option<String>, Box<ffi::BindingError>> {
    bytes.map(|v| text(v).map(str::to_owned)).transpose()
}
pub(crate) fn write(
    value: impl AsRef<str>,
    out: &mut diplomat_runtime::DiplomatWrite,
) -> Result<(), Box<ffi::BindingError>> {
    use std::fmt::Write;
    let value = value.as_ref();
    if value.contains('\0') {
        return Err(local_error(1, "text must not contain NUL"));
    }
    out.write_str(value)
        .map_err(|_| local_error(9, "output write failed"))
}
/// Writes an optional string for a `fn(&self, out: &mut DiplomatWrite) -> Option<()>`
/// method, which every generated binding surfaces as a nullable string.
///
/// This shape has no error channel, and needs none: `DiplomatWrite` never
/// fails a write (a failed grow is flagged on the writer and reported by the
/// binding reading it back). Embedded NUL characters are written as-is; only
/// the C facade needs NUL-free output, and it rejects them itself.
pub(crate) fn write_optional(
    value: Option<impl AsRef<str>>,
    out: &mut diplomat_runtime::DiplomatWrite,
) -> Option<()> {
    use std::fmt::Write;
    let _ = out.write_str(value?.as_ref());
    Some(())
}
/// Maps a core [`Environment`](fatoora_core::config::Environment) to its FFI
/// enum. The core enum is `#[non_exhaustive]`; an environment these bindings do
/// not know yet is reported as an internal error rather than silently mapped
/// to a different environment.
pub(crate) fn environment_to_ffi(
    value: fatoora_core::config::Environment,
) -> Result<ffi::Environment, Box<ffi::BindingError>> {
    use fatoora_core::config::Environment as Core;
    match value {
        Core::NonProduction => Ok(ffi::Environment::NonProduction),
        Core::Simulation => Ok(ffi::Environment::Simulation),
        Core::Production => Ok(ffi::Environment::Production),
        _ => Err(local_error(
            9,
            "environment is not supported by this binding version",
        )),
    }
}
impl From<ffi::Environment> for fatoora_core::config::Environment {
    fn from(value: ffi::Environment) -> Self {
        match value {
            ffi::Environment::NonProduction => Self::NonProduction,
            ffi::Environment::Simulation => Self::Simulation,
            ffi::Environment::Production => Self::Production,
        }
    }
}
/// Run `f` with the host-supplied current time (RFC 3339) for pre-sign
/// certificate checks and the signing time. WASM has no system clock; native targets validate the
/// value and keep using the system clock, so it never overrides them.
pub(crate) fn with_host_time<T>(
    host_time: &diplomat_runtime::DiplomatStr,
    f: impl FnOnce() -> Result<T, Box<ffi::BindingError>>,
) -> Result<T, Box<ffi::BindingError>> {
    let now = chrono::DateTime::parse_from_rfc3339(text(host_time)?)
        .map_err(|_| local_error(1, "host time must be an RFC 3339 timestamp"))?;
    #[cfg(target_arch = "wasm32")]
    return fatoora_core::host_clock::with_host_time(now, f);
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = now;
        f()
    }
}

/// A consumable pending signature: the prehash stays readable after `finish`.
pub(crate) struct Pending<T> {
    pub(crate) prehash: [u8; 32],
    inner: Option<T>,
}

impl<T> Pending<T> {
    pub(crate) fn take(&mut self) -> Result<T, Box<ffi::BindingError>> {
        self.inner
            .take()
            .ok_or_else(|| local_error(1, "pending signature has been consumed"))
    }
}

macro_rules! pending_from {
    ($($core:ty),*) => {$(
        impl From<$core> for Pending<$core> {
            fn from(pending: $core) -> Self {
                Self { prehash: *pending.prehash(), inner: Some(pending) }
            }
        }
    )*};
}
pending_from!(
    fatoora_core::invoice::sign::PendingInvoiceSignature,
    fatoora_core::invoice::sign::PendingXmlSignature,
    fatoora_core::csr::PendingCsrSignature
);

pub(crate) fn boundary<T>(
    f: impl FnOnce() -> Result<T, Box<ffi::BindingError>>,
) -> Result<T, Box<ffi::BindingError>> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(result) => result,
        Err(payload) => {
            if let Err(nested) =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| drop(payload)))
            {
                std::mem::forget(nested);
            }
            Err(local_error(9, "internal operation panicked"))
        }
    }
}

/// Readers for `DiplomatWrite` outputs in unit tests.
#[cfg(test)]
pub(crate) mod test_support {
    use diplomat_runtime::DiplomatWrite;

    /// Returns what `f` writes into a fresh `DiplomatWrite`.
    pub(crate) fn written(f: impl FnOnce(&mut DiplomatWrite)) -> String {
        struct Writer(*mut DiplomatWrite);
        impl Drop for Writer {
            fn drop(&mut self) {
                // SAFETY: the buffer was created by `diplomat_buffer_write_create`.
                unsafe { diplomat_runtime::diplomat_buffer_write_destroy(self.0) }
            }
        }
        let out = Writer(diplomat_runtime::diplomat_buffer_write_create(0));
        // SAFETY: the buffer stays alive until `out` is dropped.
        unsafe {
            f(&mut *out.0);
            String::from_utf8((*out.0).as_bytes().to_vec()).unwrap()
        }
    }

    /// Reads a `fn(&self, out: &mut DiplomatWrite) -> Option<()>` optional string.
    pub(crate) fn optional_written(
        f: impl FnOnce(&mut DiplomatWrite) -> Option<()>,
    ) -> Option<String> {
        let mut present = None;
        let value = written(|out| present = f(out));
        present.map(|()| value)
    }
}

#[cfg(test)]
mod tests {
    use super::{boundary, environment_to_ffi, ffi::Environment, write_optional};
    use fatoora_core::config::Environment as Core;

    #[test]
    fn environments_round_trip() {
        for env in [
            Environment::NonProduction,
            Environment::Simulation,
            Environment::Production,
        ] {
            let core = Core::from(env);
            assert_eq!(environment_to_ffi(core).ok(), Some(env));
        }
        assert_eq!(Core::from(Environment::Simulation), Core::Simulation);
    }

    #[test]
    fn panic_after_consumption_returns_internal_error() {
        let mut state = Some("owned builder state");
        let error = boundary::<()>(|| {
            let _owned = state.take();
            panic!("operation failed");
        })
        .err()
        .unwrap();
        assert_eq!(error.code(), 9);
        assert!(state.is_none());
    }

    #[test]
    fn panicking_payload_destructor_is_contained() {
        struct Payload;
        impl Drop for Payload {
            fn drop(&mut self) {
                panic!("payload destructor");
            }
        }
        let error = boundary::<()>(|| std::panic::panic_any(Payload))
            .err()
            .unwrap();
        assert_eq!(error.code(), 9);
    }

    #[test]
    fn optional_strings_write_only_when_present() {
        let read = |value: Option<&str>| {
            let out = diplomat_runtime::diplomat_buffer_write_create(0);
            // SAFETY: `out` is a live buffer until the destroy call below.
            unsafe {
                let present = write_optional(value, &mut *out);
                let text = String::from_utf8((*out).as_bytes().to_vec()).unwrap();
                diplomat_runtime::diplomat_buffer_write_destroy(out);
                (present, text)
            }
        };
        assert_eq!(read(None), (None, String::new()));
        assert_eq!(read(Some("")), (Some(()), String::new()));
        assert_eq!(read(Some("a\0b")), (Some(()), "a\0b".into()));
    }
}

#[diplomat::bridge]
#[diplomat::abi_rename = "fatoora_{0}"]
#[diplomat::attr(cpp, namespace = "fatoora")]
pub mod ffi {
    use super::ErrorData;
    use crate::api::ffi::InvoiceOutcome;
    use crate::validation::ffi::{ZatcaFinding, ZatcaValidationReport};
    use std::fmt::Write;
    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    #[diplomat::attr(kotlin, error)]
    pub struct BindingError(pub(super) ErrorData);
    impl BindingError {
        pub fn code(&self) -> i32 {
            self.0.code
        }
        pub fn message(&self, out: &mut diplomat_runtime::DiplomatWrite) {
            let _ = out.write_str(&self.0.message.replace('\0', "\\0"));
        }
        pub fn details_json(&self, out: &mut diplomat_runtime::DiplomatWrite) {
            let _ = out.write_str(&self.0.details);
        }
        /// The report of a failed check before issuance, or null for every other error.
        pub fn issuance_report(&self) -> Option<Box<ZatcaValidationReport>> {
            let error = self.0.issuance.as_ref()?;
            Some(Box::new(ZatcaValidationReport(error.report().clone())))
        }
        /// How many findings a failed check before issuance has, warnings too; 0 for every
        /// other error.
        pub fn issuance_findings_len(&self) -> usize {
            let error = self.0.issuance.as_ref();
            error.map_or(0, |error| error.findings().count())
        }
        /// The finding at `index`: those of the report, then those of the checks that it does
        /// not cover. Null if there is none.
        pub fn issuance_finding(&self, index: usize) -> Option<Box<ZatcaFinding>> {
            let finding = self.0.issuance.as_ref()?.findings().nth(index)?;
            Some(Box::new(ZatcaFinding(finding.clone())))
        }
        /// The HTTP status, or absent when no response arrived.
        #[diplomat::attr(not(any(c, cpp)), disable)]
        pub fn http_status(&self) -> Option<u16> {
            self.0.request.http_status
        }
        /// Whether the same request may succeed later without a change. It does not say
        /// whether ZATCA received this one.
        #[diplomat::attr(not(any(c, cpp)), disable)]
        pub fn is_transient(&self) -> bool {
            self.0.request.is_transient
        }
        /// Whether the request certainly never left. False does not mean that ZATCA
        /// received it. An error that is not from a request, such as one from loading an
        /// invoice, is false too.
        #[diplomat::attr(not(any(c, cpp)), disable)]
        pub fn is_unsent(&self) -> bool {
            self.0.request.is_unsent
        }
        /// Whether ZATCA may have the reported or cleared invoice, and sending the same signed
        /// XML again is the way to find out. If the answer was too large, raise the limit first.
        /// False does not mean that the outcome is known, or that there is nothing to send: see
        /// `is_unsent` and `is_transient`.
        #[diplomat::attr(not(any(c, cpp)), disable)]
        pub fn should_resend_to_confirm(&self) -> bool {
            self.0.request.should_resend_to_confirm
        }
        /// Whether ZATCA answered a clearance with its message that clearance is disabled. The
        /// invoice is neither cleared nor reported: pass the same signed invoice to
        /// `report_standard_invoice`. False for any other HTTP 303, and for a message that is not
        /// in English.
        #[diplomat::attr(not(any(c, cpp)), disable)]
        pub fn is_clearance_disabled(&self) -> bool {
            self.0.request.is_clearance_disabled
        }
        /// How many seconds the server asked to wait, if it did.
        #[diplomat::attr(not(any(c, cpp)), disable)]
        pub fn retry_after_seconds(&self) -> Option<u32> {
            self.0.request.retry_after_seconds
        }
        /// What ZATCA decided about the invoice, if this error is an answer of ZATCA that could
        /// be read: the same value as `ValidationResponse::outcome`. A rejection with HTTP 400
        /// is `Rejected`, like one with HTTP 200. Absent if there is no answer to read: nothing
        /// arrived, it broke off, or it had another error status than 400. See `should_resend_to_confirm`
        /// then.
        #[diplomat::attr(not(any(c, cpp)), disable)]
        pub fn outcome(&self) -> Option<InvoiceOutcome> {
            Some(match self.0.request.outcome? {
                fatoora_core::api::InvoiceOutcome::Accepted => InvoiceOutcome::Accepted,
                fatoora_core::api::InvoiceOutcome::Rejected => InvoiceOutcome::Rejected,
                fatoora_core::api::InvoiceOutcome::Duplicate => InvoiceOutcome::Duplicate,
                _ => InvoiceOutcome::Unknown,
            })
        }
    }
    /// ZATCA environment selecting the API base URL and certificate profile.
    ///
    /// Discriminants match the `u8` codes used before 0.6. .NET names it
    /// `ZatcaEnvironment` so it cannot be confused with `System.Environment`.
    #[derive(Debug, PartialEq, Eq)]
    #[diplomat::attr(dotnet, rename = "ZatcaEnvironment")]
    pub enum Environment {
        NonProduction = 0,
        Simulation = 1,
        Production = 2,
    }
}
