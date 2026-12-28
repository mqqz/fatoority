//! Owned ZATCA credentials and blocking HTTP operations for generated bindings.
use crate::common::ffi::BindingError;
use crate::common::{boundary, core_error, local_error, read_json, text, unsent, write};
use crate::invoice::ffi::SignedInvoice;
use diplomat_runtime::DiplomatStr;
use fatoora_core::api as core_api;
#[cfg(not(target_arch = "wasm32"))]
use fatoora_core::api as core;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::OnceLock;

#[cfg(not(target_arch = "wasm32"))]
static RUNTIME: OnceLock<tokio::runtime::Runtime> = OnceLock::new();

// Enter Tokio on a scoped worker so callers already inside a runtime remain supported.
// The worker cannot outlive borrowed invoice, credentials, or client objects.
#[cfg(not(target_arch = "wasm32"))]
fn run<T: Send>(
    future: impl std::future::Future<Output = Result<T, core::ZatcaError>> + Send,
) -> Result<T, Box<BindingError>> {
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .name("fatoora-http".into())
            .spawn_scoped(scope, move || {
                boundary(|| {
                    if RUNTIME.get().is_none() {
                        let runtime = tokio::runtime::Runtime::new().map_err(|err| {
                            local_error(9, &format!("runtime init failed: {err}"))
                        })?;
                        let _ = RUNTIME.set(runtime);
                    }
                    RUNTIME
                        .get()
                        .expect("runtime initialized")
                        .block_on(future)
                        .map_err(core_error)
                })
            })
            .map_err(|err| local_error(9, &format!("HTTP worker failed: {err}")))?
            .join()
            .map_err(|payload| {
                if let Err(nested) =
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| drop(payload)))
                {
                    std::mem::forget(nested);
                }
                local_error(9, "HTTP worker panicked")
            })?
    })
}

// The input of a request. An error in it says that nothing was sent.
fn request_text(value: &DiplomatStr) -> Result<&str, Box<BindingError>> {
    text(value).map_err(unsent)
}

fn optional_request_text(value: Option<&DiplomatStr>) -> Result<Option<&str>, Box<BindingError>> {
    value.map(request_text).transpose()
}

fn request_invoice(
    value: &SignedInvoice,
) -> Result<&fatoora_core::invoice::SignedInvoice, Box<BindingError>> {
    let consumed = || unsent(local_error(1, "signed invoice has been consumed"));
    value.0.as_ref().ok_or_else(consumed)
}

fn milliseconds(value: u32) -> std::time::Duration {
    std::time::Duration::from_millis(u64::from(value))
}

fn saturating_u32(value: u128) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

/// `headers_json` is a list of name and value pairs, as `HttpResponse::headers_json` gives.
fn http_response(
    status: u16,
    headers_json: &DiplomatStr,
    body: &[u8],
    finish: impl FnOnce(core_api::HttpResponse) -> core_api::HttpResponse,
) -> Result<Box<ffi::HttpResponse>, Box<BindingError>> {
    let headers: Vec<(String, String)> = read_json(headers_json)?;
    let response = core_api::HttpResponse::new(status, headers, body);
    Ok(Box::new(ffi::HttpResponse(finish(response))))
}

impl ffi::ZatcaClientBuilder {
    fn update(
        &mut self,
        f: impl FnOnce(core_api::ZatcaClientBuilder) -> core_api::ZatcaClientBuilder,
    ) -> Result<(), Box<BindingError>> {
        self.0 = f(self.0.clone());
        Ok(())
    }
}

impl From<ffi::InvoiceOperation> for core_api::InvoiceOperation {
    fn from(value: ffi::InvoiceOperation) -> Self {
        match value {
            ffi::InvoiceOperation::Reporting => Self::Reporting,
            ffi::InvoiceOperation::Clearance => Self::Clearance,
            ffi::InvoiceOperation::Compliance => Self::Compliance,
            ffi::InvoiceOperation::StandardReporting => Self::StandardReporting,
        }
    }
}

/// The core enum is `#[non_exhaustive]`: an operation these bindings do not know
/// yet is an error, not another operation.
pub(crate) fn outcome_to_ffi(outcome: fatoora_core::api::InvoiceOutcome) -> ffi::InvoiceOutcome {
    match outcome {
        fatoora_core::api::InvoiceOutcome::Accepted => ffi::InvoiceOutcome::Accepted,
        fatoora_core::api::InvoiceOutcome::Rejected => ffi::InvoiceOutcome::Rejected,
        fatoora_core::api::InvoiceOutcome::Duplicate => ffi::InvoiceOutcome::Duplicate,
        _ => ffi::InvoiceOutcome::Unknown,
    }
}

fn operation_to_ffi(
    value: core_api::InvoiceOperation,
) -> Result<ffi::InvoiceOperation, Box<BindingError>> {
    match value {
        core_api::InvoiceOperation::Reporting => Ok(ffi::InvoiceOperation::Reporting),
        core_api::InvoiceOperation::Clearance => Ok(ffi::InvoiceOperation::Clearance),
        core_api::InvoiceOperation::Compliance => Ok(ffi::InvoiceOperation::Compliance),
        core_api::InvoiceOperation::StandardReporting => {
            Ok(ffi::InvoiceOperation::StandardReporting)
        }
        _ => Err(local_error(9, "unsupported invoice operation")),
    }
}

impl From<&core_api::ReportingStatus> for ffi::ReportingStatus {
    fn from(value: &core_api::ReportingStatus) -> Self {
        match value {
            core_api::ReportingStatus::Reported => Self::Reported,
            core_api::ReportingStatus::NotReported => Self::NotReported,
            _ => Self::Unknown,
        }
    }
}

impl From<&core_api::ClearanceStatus> for ffi::ClearanceStatus {
    fn from(value: &core_api::ClearanceStatus) -> Self {
        match value {
            core_api::ClearanceStatus::Cleared => Self::Cleared,
            core_api::ClearanceStatus::NotCleared => Self::NotCleared,
            _ => Self::Unknown,
        }
    }
}

impl From<&core_api::ValidationStatus> for ffi::ValidationStatus {
    fn from(value: &core_api::ValidationStatus) -> Self {
        match value {
            core_api::ValidationStatus::Pass => Self::Pass,
            core_api::ValidationStatus::Warning => Self::Warning,
            core_api::ValidationStatus::Error => Self::Error,
            _ => Self::Unknown,
        }
    }
}

impl From<&core_api::MessageType> for ffi::MessageType {
    fn from(value: &core_api::MessageType) -> Self {
        match value {
            core_api::MessageType::Info => Self::Info,
            core_api::MessageType::Warning => Self::Warning,
            core_api::MessageType::Error => Self::Error,
            _ => Self::Unknown,
        }
    }
}

#[diplomat::bridge]
#[diplomat::abi_rename = "fatoora_{0}"]
#[diplomat::attr(cpp, namespace = "fatoora")]
pub mod ffi {
    #[cfg(not(target_arch = "wasm32"))]
    use super::run;
    use super::{
        boundary, core_api, core_error, http_response, local_error, milliseconds, operation_to_ffi,
        optional_request_text, request_invoice, request_text, saturating_u32, text, write,
    };
    use crate::common::ffi::{BindingError, Environment};
    use crate::common::write_optional;
    use crate::common::{environment_to_ffi, optional_text, write_json};
    use crate::crypto::ffi::{Bytes, Certificate, Config, Csr};
    use crate::invoice::ffi::SignedInvoice;
    use diplomat_runtime::{DiplomatStr, DiplomatWrite};

    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    #[diplomat::attr(
        nanobind,
        custom_extra_code(file = "client_bindings.cpp", location = "init_block")
    )]
    pub struct ZatcaClient(pub(crate) fatoora_core::api::ZatcaClient);
    /// Settings for a client. Everything you do not set keeps its default: 60
    /// seconds for a request, 10 seconds to connect, 16 MiB for a response, the
    /// address of the environment, and the proxy settings of the system.
    #[diplomat::opaque_mut]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct ZatcaClientBuilder(pub(crate) core_api::ZatcaClientBuilder);
    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct ComplianceCsid(
        pub(crate) fatoora_core::api::CsidCredentials<fatoora_core::api::Compliance>,
    );
    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct ProductionCsid(
        pub(crate) fatoora_core::api::CsidCredentials<fatoora_core::api::Production>,
    );
    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct ValidationResponse(pub(crate) fatoora_core::api::ValidationResponse);
    /// The invoice that ZATCA returned for a clearance request, matched with the submitted
    /// one: the same content, with a new signature and QR code. Give the buyer this one.
    ///
    /// It is not proven to come from ZATCA, and matching does not check the new signature.
    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct ClearedInvoice(fatoora_core::api::ClearedInvoice);
    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct ValidationResults(pub(crate) fatoora_core::api::ValidationResults);
    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct ValidationMessage(pub(crate) fatoora_core::api::ValidationMessage);

    /// Classification of a submission response. `Duplicate` means ZATCA had
    /// already accepted an invoice with the same hash (HTTP 208 from clearance,
    /// HTTP 409 from reporting a simplified invoice); treat it as accepted and stop resending.
    pub enum InvoiceOutcome {
        Unknown = 0,
        Accepted = 1,
        Rejected = 2,
        Duplicate = 3,
    }

    /// The kind of invoice request a response answers, which decides how to read it.
    #[derive(Debug, PartialEq, Eq)]
    pub enum InvoiceOperation {
        /// Reporting of a simplified invoice.
        Reporting = 0,
        /// Clearance of a standard invoice.
        Clearance = 1,
        /// A compliance check.
        Compliance = 2,
        /// Reporting of a standard invoice while ZATCA has disabled clearance. Unlike for a
        /// simplified invoice, HTTP 409 is an error.
        StandardReporting = 3,
    }

    /// `reportingStatus` of a reporting response.
    ///
    /// `Unknown` marks a value this binding version does not recognize; read the
    /// verbatim wire value with the sibling `*_raw` getter.
    #[derive(Debug, PartialEq, Eq)]
    pub enum ReportingStatus {
        Unknown = 0,
        /// Wire value `REPORTED`.
        Reported = 1,
        /// Wire value `NOT_REPORTED`.
        NotReported = 2,
    }

    /// `clearanceStatus` of a clearance response.
    ///
    /// `Unknown` marks a value this binding version does not recognize; read the
    /// verbatim wire value with the sibling `*_raw` getter.
    #[derive(Debug, PartialEq, Eq)]
    pub enum ClearanceStatus {
        Unknown = 0,
        /// Wire value `CLEARED`.
        Cleared = 1,
        /// Wire value `NOT_CLEARED`.
        NotCleared = 2,
    }

    /// Overall `validationResults.status`, or the `status` of one validation message.
    ///
    /// `Unknown` marks a value this binding version does not recognize; read the
    /// verbatim wire value with the sibling `*_raw` getter.
    #[derive(Debug, PartialEq, Eq)]
    pub enum ValidationStatus {
        Unknown = 0,
        /// Wire value `PASS`.
        Pass = 1,
        /// Wire value `WARNING`.
        Warning = 2,
        /// Wire value `ERROR`.
        Error = 3,
    }

    /// The `type` of a validation message.
    ///
    /// `Unknown` marks a value this binding version does not recognize; read the
    /// verbatim wire value with the sibling `*_raw` getter.
    #[derive(Debug, PartialEq, Eq)]
    pub enum MessageType {
        Unknown = 0,
        /// Wire value `INFO`.
        Info = 1,
        /// Wire value `WARNING`.
        Warning = 2,
        /// Wire value `ERROR`.
        Error = 3,
    }

    /// An HTTP response as it arrived, before it is decoded. Store its status and body, with
    /// the operation or environment of the request, to decode it again later.
    ///
    /// The body can have an invoice, or the token and secret of new credentials, so protect
    /// it and keep it out of your logs.
    #[diplomat::opaque_mut]
    #[diplomat::attr(dotnet, manually_disposable)]
    #[diplomat::attr(any(dotnet, kotlin), rename = "ZatcaHttpResponse")]
    pub struct HttpResponse(pub(crate) core_api::HttpResponse);
    impl HttpResponse {
        /// A response that you received with your own HTTP client or stored, for
        /// `decode_response` of the request or `ValidationResponse::decode_http_response`. Then
        /// add its headers: they say how long to wait. If part of the body is missing, call
        /// `mark_incomplete`.
        #[diplomat::attr(any(nanobind, dart, js), disable)]
        pub fn new(status: u16, body: &[u8]) -> Result<Box<HttpResponse>, Box<BindingError>> {
            boundary(|| {
                let response = core_api::HttpResponse::new(status, [], body);
                Ok(Box::new(HttpResponse(response)))
            })
        }
        /// Add a header to a response that you made yourself. Repeat it for each value.
        #[diplomat::attr(any(nanobind, dart, js), disable)]
        pub fn add_header(
            &mut self,
            name: &DiplomatStr,
            value: &DiplomatStr,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let (name, value) = (text(name)?.to_owned(), text(value)?.to_owned());
                self.0.add_header(name, value);
                Ok(())
            })
        }
        /// Say that part of the body is missing in a response that you made yourself, because
        /// the connection broke, for example. It is then never decoded as ZATCA's whole answer.
        #[diplomat::attr(any(nanobind, dart, js), disable)]
        pub fn mark_incomplete(&mut self) -> Result<(), Box<BindingError>> {
            boundary(|| {
                self.0 = self.0.clone().interrupted("the body is incomplete");
                Ok(())
            })
        }
        /// Say that the body of a response that you made yourself was not read to the end,
        /// because it is larger than `limit` bytes. The response is then not complete, and
        /// decoding it gives the error for a response that is too large, which the same
        /// request gets again until the limit is raised.
        #[diplomat::attr(any(nanobind, dart, js), disable)]
        pub fn mark_too_large(&mut self, limit: u32) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let limit = usize::try_from(limit).unwrap_or(usize::MAX);
                self.0 = self.0.clone().too_large(limit);
                Ok(())
            })
        }
        // For the languages that send the requests themselves.
        #[diplomat::attr(not(any(nanobind, dart, js)), disable)]
        pub fn received(
            status: u16,
            headers_json: &DiplomatStr,
            body: &[u8],
        ) -> Result<Box<HttpResponse>, Box<BindingError>> {
            boundary(|| http_response(status, headers_json, body, |response| response))
        }
        #[diplomat::attr(not(any(nanobind, dart, js)), disable)]
        pub fn interrupted(
            status: u16,
            headers_json: &DiplomatStr,
            body: &[u8],
            message: &DiplomatStr,
        ) -> Result<Box<HttpResponse>, Box<BindingError>> {
            boundary(|| {
                let message = text(message)?;
                http_response(status, headers_json, body, |r| r.interrupted(message))
            })
        }
        #[diplomat::attr(not(any(nanobind, dart, js)), disable)]
        pub fn too_large(
            status: u16,
            headers_json: &DiplomatStr,
            body: &[u8],
            limit: u32,
        ) -> Result<Box<HttpResponse>, Box<BindingError>> {
            boundary(|| {
                let limit = usize::try_from(limit).unwrap_or(usize::MAX);
                http_response(status, headers_json, body, |r| r.too_large(limit))
            })
        }
        /// The HTTP status.
        pub fn status(&self) -> u16 {
            self.0.status()
        }
        /// Every header, as a JSON list of name and value pairs.
        pub fn headers_json(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write_json(&self.0.headers(), out))
        }
        /// The first header with this name, in any case, or null when there is none.
        pub fn header(&self, name: &DiplomatStr, out: &mut DiplomatWrite) -> Option<()> {
            let name = std::str::from_utf8(name).ok()?;
            write_optional(self.0.header(name), out)
        }
        /// The exact bytes of the body, or those that arrived if it is not complete.
        pub fn body(&self) -> Result<Box<Bytes>, Box<BindingError>> {
            boundary(|| Ok(Box::new(Bytes(self.0.body().to_vec()))))
        }
        /// Whether the whole body was read. It is not if the connection broke, the request
        /// timed out or the body is larger than the limit. If you store an incomplete response,
        /// store that it is incomplete too.
        pub fn is_complete(&self) -> bool {
            self.0.is_complete()
        }
        /// The limit in bytes, if the body was not read to the end because it is larger than
        /// that, or null: for a complete body and for one that broke off. Store it with an
        /// incomplete response, because the two give different errors.
        pub fn exceeded_limit(&self) -> Option<u32> {
            let limit = self.0.exceeded_limit()?;
            Some(u32::try_from(limit).unwrap_or(u32::MAX))
        }
        /// How many seconds the server asks you to wait, from the `Retry-After` header, or
        /// null when it does not say.
        pub fn retry_after_seconds(&self) -> Option<u32> {
            let wait = self.0.retry_after()?;
            Some(saturating_u32(wait.as_secs().into()))
        }
    }

    // Diplomat expands this macro for Rust and every generated language.
    #[diplomat::macro_rules]
    macro_rules! request_accessors {
        () => {
            pub fn method(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
                boundary(|| write(self.0.request().method(), out))
            }
            pub fn url(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
                boundary(|| write(self.0.request().url(), out))
            }
            /// For `ZatcaClient::ensure_endpoint`.
            #[diplomat::attr(not(any(nanobind, dart, js)), disable)]
            pub fn endpoint(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
                boundary(|| write(self.0.request().endpoint(), out))
            }
            pub fn headers_json(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
                boundary(|| write_json(&self.0.request().headers(), out))
            }
            pub fn body(&self) -> Result<Box<Bytes>, Box<BindingError>> {
                boundary(|| Ok(Box::new(Bytes(self.0.request().body().to_vec()))))
            }
        };
    }

    /// Owned request and decoding context; contains credentials.
    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct InvoiceRequest(pub(crate) fatoora_core::api::InvoiceRequest);
    impl InvoiceRequest {
        request_accessors!();
        /// The operation of this request. Store it with the response to decode that later
        /// with `ValidationResponse`.
        pub fn operation(&self) -> Result<InvoiceOperation, Box<BindingError>> {
            boundary(|| operation_to_ffi(self.0.operation()))
        }
        pub fn decode(
            &self,
            status: u16,
            body: &[u8],
        ) -> Result<Box<ValidationResponse>, Box<BindingError>> {
            boundary(|| {
                self.0
                    .decode(status, body)
                    .map(|v| Box::new(ValidationResponse(v)))
                    .map_err(core_error)
            })
        }
        /// Decode a response from `ZatcaClient.send`. A body that is not complete is a network
        /// error, unless the status says enough.
        pub fn decode_response(
            &self,
            response: &HttpResponse,
        ) -> Result<Box<ValidationResponse>, Box<BindingError>> {
            boundary(|| {
                self.0
                    .decode_response(&response.0)
                    .map(|v| Box::new(ValidationResponse(v)))
                    .map_err(core_error)
            })
        }
    }
    /// Owned request and decoding context; contains credentials.
    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct ComplianceRequest(pub(crate) fatoora_core::api::ComplianceRequest);
    impl ComplianceRequest {
        request_accessors!();
        /// The environment of this request. Store it with the response to decode that later
        /// with `ComplianceCsid`.
        pub fn env(&self) -> Result<Environment, Box<BindingError>> {
            boundary(|| environment_to_ffi(self.0.env()))
        }
        pub fn decode(
            &self,
            status: u16,
            body: &[u8],
        ) -> Result<Box<ComplianceCsid>, Box<BindingError>> {
            boundary(|| {
                self.0
                    .decode(status, body)
                    .map(|v| Box::new(ComplianceCsid(v)))
                    .map_err(core_error)
            })
        }
        /// Decode a response from `ZatcaClient.send`. A body that is not complete is a network
        /// error, unless the status says enough.
        pub fn decode_response(
            &self,
            response: &HttpResponse,
        ) -> Result<Box<ComplianceCsid>, Box<BindingError>> {
            boundary(|| {
                self.0
                    .decode_response(&response.0)
                    .map(|v| Box::new(ComplianceCsid(v)))
                    .map_err(core_error)
            })
        }
    }
    /// Owned request and decoding context; contains credentials.
    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct ProductionRequest(pub(crate) fatoora_core::api::ProductionRequest);
    impl ProductionRequest {
        request_accessors!();
        /// The environment of this request. Store it with the response to decode that later
        /// with `ProductionCsid`.
        pub fn env(&self) -> Result<Environment, Box<BindingError>> {
            boundary(|| environment_to_ffi(self.0.env()))
        }
        pub fn decode(
            &self,
            status: u16,
            body: &[u8],
        ) -> Result<Box<ProductionCsid>, Box<BindingError>> {
            boundary(|| {
                self.0
                    .decode(status, body)
                    .map(|v| Box::new(ProductionCsid(v)))
                    .map_err(core_error)
            })
        }
        /// Decode a response from `ZatcaClient.send`. A body that is not complete is a network
        /// error, unless the status says enough.
        pub fn decode_response(
            &self,
            response: &HttpResponse,
        ) -> Result<Box<ProductionCsid>, Box<BindingError>> {
            boundary(|| {
                self.0
                    .decode_response(&response.0)
                    .map(|v| Box::new(ProductionCsid(v)))
                    .map_err(core_error)
            })
        }
    }
    /// Owned request and decoding context; contains credentials.
    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct RenewalRequest(pub(crate) fatoora_core::api::RenewalRequest);
    impl RenewalRequest {
        request_accessors!();
        /// The environment of this request. Store it with the response to decode that later
        /// with `RenewalOutcome`.
        pub fn env(&self) -> Result<Environment, Box<BindingError>> {
            boundary(|| environment_to_ffi(self.0.env()))
        }
        pub fn decode(
            &self,
            status: u16,
            body: &[u8],
        ) -> Result<Box<RenewalOutcome>, Box<BindingError>> {
            boundary(|| {
                self.0
                    .decode(status, body)
                    .map(|v| Box::new(RenewalOutcome(v)))
                    .map_err(core_error)
            })
        }
        /// Decode a response from `ZatcaClient.send`. A body that is not complete is a network
        /// error, unless the status says enough.
        pub fn decode_response(
            &self,
            response: &HttpResponse,
        ) -> Result<Box<RenewalOutcome>, Box<BindingError>> {
            boundary(|| {
                self.0
                    .decode_response(&response.0)
                    .map(|v| Box::new(RenewalOutcome(v)))
                    .map_err(core_error)
            })
        }
    }

    /// What ZATCA returned for a renewal. Exactly one of the two credentials is
    /// present: compliance credentials that must pass the compliance checks first, or
    /// the new production credentials. Keep the current production credentials until
    /// you have the new ones.
    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct RenewalOutcome(pub(crate) core_api::RenewalOutcome);
    impl RenewalOutcome {
        /// Decode the response to a renewal from its HTTP status and body, for example
        /// one stored before a restart. `environment` is the one the request went to:
        /// the response does not say it. The body has the token and secret, so protect
        /// it like the credentials.
        pub fn decode_response(
            environment: Environment,
            status: u16,
            body: &[u8],
        ) -> Result<Box<RenewalOutcome>, Box<BindingError>> {
            boundary(|| {
                core_api::RenewalOutcome::decode_response(environment.into(), status, body)
                    .map(|v| Box::new(RenewalOutcome(v)))
                    .map_err(core_error)
            })
        }
        /// The credentials for the compliance checks, to exchange for production
        /// credentials afterwards. Absent when the renewal is complete.
        pub fn compliance_csid(&self) -> Result<Option<Box<ComplianceCsid>>, Box<BindingError>> {
            boundary(|| {
                Ok(match &self.0 {
                    core_api::RenewalOutcome::ComplianceRequired(credentials) => {
                        Some(Box::new(ComplianceCsid(credentials.clone())))
                    }
                    core_api::RenewalOutcome::Renewed(_) => None,
                })
            })
        }
        /// The new production credentials. Absent while compliance checks are required.
        pub fn production_csid(&self) -> Result<Option<Box<ProductionCsid>>, Box<BindingError>> {
            boundary(|| {
                Ok(match &self.0 {
                    core_api::RenewalOutcome::Renewed(credentials) => {
                        Some(Box::new(ProductionCsid(credentials.clone())))
                    }
                    core_api::RenewalOutcome::ComplianceRequired(_) => None,
                })
            })
        }
    }
    impl ComplianceCsid {
        pub fn new(
            environment: Environment,
            request_id: Option<&DiplomatStr>,
            token: &DiplomatStr,
            secret: &DiplomatStr,
        ) -> Result<Box<Self>, Box<BindingError>> {
            boundary(|| {
                Ok(Box::new(Self(fatoora_core::api::CsidCredentials::<
                    fatoora_core::api::Compliance,
                >::new(
                    environment.into(),
                    optional_text(request_id)?,
                    text(token)?,
                    text(secret)?,
                ))))
            })
        }
        /// Decode the response to a compliance credential request from its HTTP status and
        /// body, for example one stored before a restart. `environment` is the one the
        /// request went to: the response does not say it. The body has the token and
        /// secret, so protect it like the credentials.
        pub fn decode_response(
            environment: Environment,
            status: u16,
            body: &[u8],
        ) -> Result<Box<ComplianceCsid>, Box<BindingError>> {
            boundary(|| {
                core_api::ComplianceCsid::decode_response(environment.into(), status, body)
                    .map(|v| Box::new(ComplianceCsid(v)))
                    .map_err(core_error)
            })
        }
        pub fn env(&self) -> Result<Environment, Box<BindingError>> {
            boundary(|| environment_to_ffi(self.0.env()))
        }
        pub fn request_id(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.request_id(), out)
        }
        pub fn binary_security_token(
            &self,
            output: &mut DiplomatWrite,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.binary_security_token(), output))
        }
        pub fn secret(&self, output: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.secret(), output))
        }
        /// The certificate in the binary security token, to sign invoices with or to check its expiry.
        pub fn certificate(&self) -> Result<Box<Certificate>, Box<BindingError>> {
            boundary(|| {
                let certificate = self.0.certificate().map_err(core_error)?;
                Ok(Box::new(Certificate(certificate)))
            })
        }
    }

    impl ProductionCsid {
        pub fn new(
            environment: Environment,
            request_id: Option<&DiplomatStr>,
            token: &DiplomatStr,
            secret: &DiplomatStr,
        ) -> Result<Box<Self>, Box<BindingError>> {
            boundary(|| {
                Ok(Box::new(Self(fatoora_core::api::CsidCredentials::<
                    fatoora_core::api::Production,
                >::new(
                    environment.into(),
                    optional_text(request_id)?,
                    text(token)?,
                    text(secret)?,
                ))))
            })
        }
        /// Decode the response to a first production credential request from its HTTP
        /// status and body, for example one stored before a restart. Decode a renewal
        /// with `RenewalOutcome` instead. `environment` is the one the request went to:
        /// the response does not say it. The body has the token and secret, so protect
        /// it like the credentials.
        pub fn decode_response(
            environment: Environment,
            status: u16,
            body: &[u8],
        ) -> Result<Box<ProductionCsid>, Box<BindingError>> {
            boundary(|| {
                core_api::ProductionCsid::decode_response(environment.into(), status, body)
                    .map(|v| Box::new(ProductionCsid(v)))
                    .map_err(core_error)
            })
        }
        pub fn env(&self) -> Result<Environment, Box<BindingError>> {
            boundary(|| environment_to_ffi(self.0.env()))
        }
        pub fn request_id(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.request_id(), out)
        }
        pub fn binary_security_token(
            &self,
            output: &mut DiplomatWrite,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.binary_security_token(), output))
        }
        pub fn secret(&self, output: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.secret(), output))
        }
        /// The certificate in the binary security token, to sign invoices with or to check its expiry.
        pub fn certificate(&self) -> Result<Box<Certificate>, Box<BindingError>> {
            boundary(|| {
                let certificate = self.0.certificate().map_err(core_error)?;
                Ok(Box::new(Certificate(certificate)))
            })
        }
    }

    impl ZatcaClientBuilder {
        pub fn new(config: &Config) -> Box<Self> {
            Box::new(Self(core_api::ZatcaClient::builder(config.0.clone())))
        }
        /// Limit each whole request, from connecting until the response is read, in
        /// milliseconds. After a timeout ZATCA may still have processed the request.
        pub fn set_timeout(&mut self, timeout_ms: u32) -> Result<(), Box<BindingError>> {
            boundary(|| self.update(|b| b.timeout(milliseconds(timeout_ms))))
        }
        /// Limit making a connection, with the DNS lookup and the TLS handshake, in
        /// milliseconds. It counts towards the timeout of the request.
        #[diplomat::attr(js, disable)]
        pub fn set_connect_timeout(&mut self, timeout_ms: u32) -> Result<(), Box<BindingError>> {
            boundary(|| self.update(|b| b.connect_timeout(milliseconds(timeout_ms))))
        }
        /// Limit the size of a response, in bytes. Reading stops at the limit, and the
        /// request fails with a network error.
        pub fn set_max_response_bytes(&mut self, bytes: u32) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let bytes = usize::try_from(bytes).unwrap_or(usize::MAX);
                self.update(|b| b.max_response_bytes(bytes))
            })
        }
        /// Send the requests, with the credentials and invoices in them, to another
        /// address: a test server, or a gateway that you are allowed to use. A
        /// production client only takes an https address, or http to this machine.
        pub fn set_endpoint(&mut self, url: &DiplomatStr) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let url = text(url)?;
                self.update(|b| b.endpoint(url))
            })
        }
        /// Send every request through this HTTP proxy, whatever the proxy settings of
        /// the system are. The URL can have a user name and password. A production
        /// client does not take a proxy together with an http endpoint.
        #[diplomat::attr(any(js, dart), disable)]
        pub fn set_proxy(&mut self, url: &DiplomatStr) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let url = text(url)?;
                self.update(|b| b.proxy(url))
            })
        }
        /// Connect directly, and ignore the proxy settings of the system.
        #[diplomat::attr(any(js, dart), disable)]
        pub fn disable_proxy(&mut self) -> Result<(), Box<BindingError>> {
            boundary(|| self.update(|b| b.no_proxy()))
        }
        /// Make the sandbox answer every clearance as if ZATCA had disabled clearance, to try
        /// what your application does then. It changes nothing at ZATCA. For simulation and
        /// production it is an invalid setting.
        pub fn disable_sandbox_clearance(&mut self) -> Result<(), Box<BindingError>> {
            boundary(|| self.update(|b| b.disable_sandbox_clearance()))
        }
        /// Create the client. Invalid settings are reported here. The builder can be
        /// used again.
        pub fn build(&self) -> Result<Box<ZatcaClient>, Box<BindingError>> {
            boundary(|| {
                self.0
                    .clone()
                    .build()
                    .map(|value| Box::new(ZatcaClient(value)))
                    .map_err(core_error)
            })
        }
    }

    impl ZatcaClient {
        pub fn new(config: &Config) -> Result<Box<Self>, Box<BindingError>> {
            boundary(|| {
                fatoora_core::api::ZatcaClient::new(config.0.clone())
                    .map(|value| Box::new(Self(value)))
                    .map_err(core_error)
            })
        }
        /// Create a client whose requests fail with a network error after
        /// the given number of milliseconds. Zero is rejected.
        #[diplomat::attr(any(js, dart), disable)]
        pub fn with_timeout(
            config: &Config,
            timeout_ms: u32,
        ) -> Result<Box<Self>, Box<BindingError>> {
            boundary(|| {
                fatoora_core::api::ZatcaClient::with_timeout(
                    config.0.clone(),
                    milliseconds(timeout_ms),
                )
                .map(|value| Box::new(Self(value)))
                .map_err(core_error)
            })
        }
        // The limits, for the languages that send the requests themselves.
        #[diplomat::attr(not(any(nanobind, dart, js)), disable)]
        pub fn timeout_ms(&self) -> u32 {
            saturating_u32(self.0.timeout().as_millis())
        }
        #[diplomat::attr(not(any(nanobind, dart)), disable)]
        pub fn connect_timeout_ms(&self) -> u32 {
            saturating_u32(self.0.connect_timeout().as_millis())
        }
        #[diplomat::attr(not(any(nanobind, dart, js)), disable)]
        pub fn max_response_bytes(&self) -> u32 {
            saturating_u32(self.0.max_response_bytes() as u128)
        }
        #[cfg(not(target_arch = "wasm32"))]
        #[diplomat::attr(any(js, dart), disable)]
        pub fn request_compliance_csid(
            &self,
            csr: &Csr,
            otp: &DiplomatStr,
        ) -> Result<Box<ComplianceCsid>, Box<BindingError>> {
            boundary(|| {
                run(self.0.request_compliance_csid(&csr.0, request_text(otp)?))
                    .map(|value| Box::new(ComplianceCsid(value)))
            })
        }
        #[cfg(not(target_arch = "wasm32"))]
        #[diplomat::attr(any(js, dart), disable)]
        pub fn request_production_csid(
            &self,
            credentials: &ComplianceCsid,
        ) -> Result<Box<ProductionCsid>, Box<BindingError>> {
            boundary(|| {
                run(self.0.request_production_csid(&credentials.0))
                    .map(|value| Box::new(ProductionCsid(value)))
            })
        }
        /// Renew production credentials with a new CSR and one-time password.
        ///
        /// `accept_language` is the language of ZATCA's messages: `en`, the default, or `ar`, with
        /// or without a region. Another value is an invalid input error.
        #[cfg(not(target_arch = "wasm32"))]
        #[diplomat::attr(any(js, dart), disable)]
        pub fn renew_csid(
            &self,
            credentials: &ProductionCsid,
            csr: &Csr,
            otp: &DiplomatStr,
            accept_language: Option<&DiplomatStr>,
        ) -> Result<Box<RenewalOutcome>, Box<BindingError>> {
            boundary(|| {
                run(self.0.renew_csid(
                    &credentials.0,
                    &csr.0,
                    request_text(otp)?,
                    optional_request_text(accept_language)?,
                ))
                .map(|value| Box::new(RenewalOutcome(value)))
            })
        }
        #[cfg(not(target_arch = "wasm32"))]
        #[diplomat::attr(any(js, dart), disable)]
        pub fn check_invoice_compliance(
            &self,
            invoice: &SignedInvoice,
            credentials: &ComplianceCsid,
        ) -> Result<Box<ValidationResponse>, Box<BindingError>> {
            boundary(|| {
                let invoice = request_invoice(invoice)?;
                run(self.0.check_invoice_compliance(invoice, &credentials.0))
                    .map(|value| Box::new(ValidationResponse(value)))
            })
        }
        /// Report a simplified invoice.
        ///
        /// `accept_language` is the language of ZATCA's messages: `en`, the default, or `ar`, with
        /// or without a region. Another value is an invalid input error.
        #[cfg(not(target_arch = "wasm32"))]
        #[diplomat::attr(any(js, dart), disable)]
        pub fn report_simplified_invoice(
            &self,
            invoice: &SignedInvoice,
            credentials: &ProductionCsid,
            accept_language: Option<&DiplomatStr>,
        ) -> Result<Box<ValidationResponse>, Box<BindingError>> {
            boundary(|| {
                let invoice = request_invoice(invoice)?;
                run(self.0.report_simplified_invoice(
                    invoice,
                    &credentials.0,
                    optional_request_text(accept_language)?,
                ))
                .map(|value| Box::new(ValidationResponse(value)))
            })
        }
        /// Clear a standard invoice, credit note or debit note.
        ///
        /// If ZATCA says that clearance is disabled, `BindingError::is_clearance_disabled` is
        /// true for the error. Then pass the same invoice to `report_standard_invoice`. Only the
        /// English message is recognised, so leave `accept_language` unset, or `en`.
        #[cfg(not(target_arch = "wasm32"))]
        #[diplomat::attr(any(js, dart), disable)]
        pub fn clear_standard_invoice(
            &self,
            invoice: &SignedInvoice,
            credentials: &ProductionCsid,
            accept_language: Option<&DiplomatStr>,
        ) -> Result<Box<ValidationResponse>, Box<BindingError>> {
            boundary(|| {
                let invoice = request_invoice(invoice)?;
                run(self.0.clear_standard_invoice(
                    invoice,
                    &credentials.0,
                    optional_request_text(accept_language)?,
                ))
                .map(|value| Box::new(ValidationResponse(value)))
            })
        }
        /// Report a standard invoice, credit note or debit note while ZATCA has disabled
        /// clearance. The response has no cleared invoice.
        ///
        /// Use it only after `clear_standard_invoice` failed for this invoice with an error for
        /// which `BindingError::is_clearance_disabled` is true, and pass the same signed invoice.
        /// HTTP 409 is an error here: ZATCA describes it as a duplicate only for simplified
        /// invoices. The invoice may already be reported, so read the message.
        ///
        /// `accept_language` is the language of ZATCA's messages: `en`, the default, or `ar`, with
        /// or without a region. Another value is an invalid input error.
        #[cfg(not(target_arch = "wasm32"))]
        #[diplomat::attr(any(js, dart), disable)]
        pub fn report_standard_invoice(
            &self,
            invoice: &SignedInvoice,
            credentials: &ProductionCsid,
            accept_language: Option<&DiplomatStr>,
        ) -> Result<Box<ValidationResponse>, Box<BindingError>> {
            boundary(|| {
                let invoice = request_invoice(invoice)?;
                run(self.0.report_standard_invoice(
                    invoice,
                    &credentials.0,
                    optional_request_text(accept_language)?,
                ))
                .map(|value| Box::new(ValidationResponse(value)))
            })
        }
    }
    impl ZatcaClient {
        /// Send the request once and return the response before it is decoded, whatever its
        /// status is. Store it, then pass it to `decode_response` of the request.
        #[cfg(not(target_arch = "wasm32"))]
        #[diplomat::attr(any(js, dart), disable)]
        pub fn send_invoice_request(
            &self,
            request: &InvoiceRequest,
        ) -> Result<Box<HttpResponse>, Box<BindingError>> {
            boundary(|| run(self.0.send(&request.0)).map(|value| Box::new(HttpResponse(value))))
        }
        /// Send the request once and return the response before it is decoded, whatever its
        /// status is. Store it, then pass it to `decode_response` of the request.
        #[cfg(not(target_arch = "wasm32"))]
        #[diplomat::attr(any(js, dart), disable)]
        pub fn send_compliance_request(
            &self,
            request: &ComplianceRequest,
        ) -> Result<Box<HttpResponse>, Box<BindingError>> {
            boundary(|| run(self.0.send(&request.0)).map(|value| Box::new(HttpResponse(value))))
        }
        /// Send the request once and return the response before it is decoded, whatever its
        /// status is. Store it, then pass it to `decode_response` of the request.
        #[cfg(not(target_arch = "wasm32"))]
        #[diplomat::attr(any(js, dart), disable)]
        pub fn send_production_request(
            &self,
            request: &ProductionRequest,
        ) -> Result<Box<HttpResponse>, Box<BindingError>> {
            boundary(|| run(self.0.send(&request.0)).map(|value| Box::new(HttpResponse(value))))
        }
        /// Send the request once and return the response before it is decoded, whatever its
        /// status is. Store it, then pass it to `decode_response` of the request.
        #[cfg(not(target_arch = "wasm32"))]
        #[diplomat::attr(any(js, dart), disable)]
        pub fn send_renewal_request(
            &self,
            request: &RenewalRequest,
        ) -> Result<Box<HttpResponse>, Box<BindingError>> {
            boundary(|| run(self.0.send(&request.0)).map(|value| Box::new(HttpResponse(value))))
        }
        /// Refuse a request that a client with another endpoint prepared, for the languages
        /// that send the requests themselves.
        #[diplomat::attr(not(any(nanobind, dart, js)), disable)]
        pub fn ensure_endpoint(&self, endpoint: &DiplomatStr) -> Result<(), Box<BindingError>> {
            boundary(|| {
                self.0
                    .ensure_endpoint(request_text(endpoint)?)
                    .map_err(core_error)
            })
        }
        pub fn prepare_request_compliance_csid(
            &self,
            csr: &Csr,
            otp: &DiplomatStr,
        ) -> Result<Box<ComplianceRequest>, Box<BindingError>> {
            boundary(|| {
                self.0
                    .prepare_request_compliance_csid(&csr.0, request_text(otp)?)
                    .map(|value| Box::new(ComplianceRequest(value)))
                    .map_err(core_error)
            })
        }
        pub fn prepare_request_production_csid(
            &self,
            credentials: &ComplianceCsid,
        ) -> Result<Box<ProductionRequest>, Box<BindingError>> {
            boundary(|| {
                self.0
                    .prepare_request_production_csid(&credentials.0)
                    .map(|value| Box::new(ProductionRequest(value)))
                    .map_err(core_error)
            })
        }
        /// Prepare the renewal of production credentials, to send it yourself.
        ///
        /// `accept_language` is the language of ZATCA's messages: `en`, the default, or `ar`, with
        /// or without a region. Another value is an invalid input error.
        pub fn prepare_renew_csid(
            &self,
            credentials: &ProductionCsid,
            csr: &Csr,
            otp: &DiplomatStr,
            accept_language: Option<&DiplomatStr>,
        ) -> Result<Box<RenewalRequest>, Box<BindingError>> {
            boundary(|| {
                self.0
                    .prepare_renew_csid(
                        &credentials.0,
                        &csr.0,
                        request_text(otp)?,
                        optional_request_text(accept_language)?,
                    )
                    .map(|value| Box::new(RenewalRequest(value)))
                    .map_err(core_error)
            })
        }
        pub fn prepare_check_invoice_compliance(
            &self,
            invoice: &SignedInvoice,
            credentials: &ComplianceCsid,
        ) -> Result<Box<InvoiceRequest>, Box<BindingError>> {
            boundary(|| {
                let invoice = request_invoice(invoice)?;
                self.0
                    .prepare_check_invoice_compliance(invoice, &credentials.0)
                    .map(|value| Box::new(InvoiceRequest(value)))
                    .map_err(core_error)
            })
        }
        /// Prepare the report of a simplified invoice, to send it yourself.
        ///
        /// `accept_language` is the language of ZATCA's messages: `en`, the default, or `ar`, with
        /// or without a region. Another value is an invalid input error.
        pub fn prepare_report_simplified_invoice(
            &self,
            invoice: &SignedInvoice,
            credentials: &ProductionCsid,
            accept_language: Option<&DiplomatStr>,
        ) -> Result<Box<InvoiceRequest>, Box<BindingError>> {
            boundary(|| {
                let invoice = request_invoice(invoice)?;
                self.0
                    .prepare_report_simplified_invoice(
                        invoice,
                        &credentials.0,
                        optional_request_text(accept_language)?,
                    )
                    .map(|value| Box::new(InvoiceRequest(value)))
                    .map_err(core_error)
            })
        }
        /// Prepare the clearance of a standard invoice, to send it yourself. Leave
        /// `accept_language` unset, or `en`: that clearance is disabled is only recognised in
        /// English.
        pub fn prepare_clear_standard_invoice(
            &self,
            invoice: &SignedInvoice,
            credentials: &ProductionCsid,
            accept_language: Option<&DiplomatStr>,
        ) -> Result<Box<InvoiceRequest>, Box<BindingError>> {
            boundary(|| {
                let invoice = request_invoice(invoice)?;
                self.0
                    .prepare_clear_standard_invoice(
                        invoice,
                        &credentials.0,
                        optional_request_text(accept_language)?,
                    )
                    .map(|value| Box::new(InvoiceRequest(value)))
                    .map_err(core_error)
            })
        }
        /// Prepare the report of a standard invoice while ZATCA has disabled clearance, to send
        /// it yourself. Use it only after the clearance of this invoice failed with an error for
        /// which `BindingError::is_clearance_disabled` is true, and pass the same signed invoice.
        /// HTTP 409 is an error here, although the invoice may already be reported.
        ///
        /// `accept_language` is the language of ZATCA's messages: `en`, the default, or `ar`, with
        /// or without a region. Another value is an invalid input error.
        pub fn prepare_report_standard_invoice(
            &self,
            invoice: &SignedInvoice,
            credentials: &ProductionCsid,
            accept_language: Option<&DiplomatStr>,
        ) -> Result<Box<InvoiceRequest>, Box<BindingError>> {
            boundary(|| {
                let invoice = request_invoice(invoice)?;
                self.0
                    .prepare_report_standard_invoice(
                        invoice,
                        &credentials.0,
                        optional_request_text(accept_language)?,
                    )
                    .map(|value| Box::new(InvoiceRequest(value)))
                    .map_err(core_error)
            })
        }
    }
    impl ClearedInvoice {
        /// The exact XML that ZATCA returned. Store it without changes.
        pub fn xml(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.xml(), out))
        }
        /// The UUID, the same as in the submitted invoice.
        pub fn uuid(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.uuid().as_str(), out))
        }
        /// The invoice hash of the returned XML, the same as of the submitted invoice.
        pub fn invoice_hash(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.invoice_hash().as_str(), out))
        }
        /// The QR code to print on the invoice, in Base64.
        pub fn qr_code(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.qr_code(), out))
        }
        /// Verify the new signature with the certificate inside the XML.
        ///
        /// Success does not mean that the certificate is from ZATCA: its issuer, expiry and
        /// revocation are not checked. This always fails for an invoice from the developer
        /// sandbox, whose sample certificate does not belong to the signature.
        pub fn verify_signature(&self) -> Result<(), Box<BindingError>> {
            boundary(|| self.0.verify_signature().map_err(core_error))
        }
        /// The certificate that is next to the new signature in the XML, to record who signed
        /// or to notice that the key changed. It is read and not checked: `verify_signature`
        /// says whether its key made the signature, and nothing says that it is ZATCA's.
        /// Compare `public_key_spki_der` of the certificates: the simulation signs with a
        /// P-256 key, for which `public_key` is an error. An error if the XML does not have
        /// exactly one certificate that can be read.
        pub fn signer_certificate(&self) -> Result<Box<Certificate>, Box<BindingError>> {
            boundary(|| {
                let certificate = self.0.signer_certificate().map_err(core_error)?;
                Ok(Box::new(Certificate(certificate)))
            })
        }
    }
    impl ValidationResponse {
        /// Decode the response to `operation` from its HTTP status and body, for example
        /// one stored before a restart. The result is the same as from the client or the
        /// prepared request. A status or operation inside the body is ignored. The body has to
        /// be complete.
        pub fn decode_response(
            operation: InvoiceOperation,
            status: u16,
            body: &[u8],
        ) -> Result<Box<ValidationResponse>, Box<BindingError>> {
            boundary(|| {
                core_api::ValidationResponse::decode_response(operation.into(), status, body)
                    .map(|v| Box::new(ValidationResponse(v)))
                    .map_err(core_error)
            })
        }
        /// Decode the response to `operation`, also if its body is not complete, by the same
        /// rules as the prepared request. An incomplete response is never accepted and never
        /// a duplicate: it is a network error if the body matters, and otherwise the error of
        /// its status.
        pub fn decode_http_response(
            operation: InvoiceOperation,
            response: &HttpResponse,
        ) -> Result<Box<ValidationResponse>, Box<BindingError>> {
            boundary(|| {
                core_api::ValidationResponse::decode_http_response(operation.into(), &response.0)
                    .map(|v| Box::new(ValidationResponse(v)))
                    .map_err(core_error)
            })
        }
        pub fn http_status(&self) -> Option<u16> {
            self.0.http_status()
        }
        pub fn outcome(&self) -> InvoiceOutcome {
            super::outcome_to_ffi(self.0.outcome())
        }
        /// Whether ZATCA may have the reported or cleared invoice, and sending the same signed
        /// XML again is the way to find out: the outcome is unknown. If the second answer is the
        /// same, look into it yourself. ZATCA only recognises a duplicate for 24 hours. False
        /// for a compliance check, which neither reports nor clears the invoice. The library
        /// never sends anything again on its own.
        pub fn should_resend_to_confirm(&self) -> bool {
            self.0.should_resend_to_confirm()
        }
        pub fn ensure_accepted(&self) -> Result<(), Box<BindingError>> {
            boundary(|| self.0.ensure_accepted().map_err(core_error))
        }
        /// Get the cleared invoice, after checking that it is the submitted one.
        ///
        /// Fails unless ZATCA accepted the clearance request and returned an invoice with the
        /// same UUID and invoice hash, a new signature, and a QR code that belongs to both. A
        /// duplicate works too, if ZATCA returned the invoice again. If it did not, the cleared
        /// invoice in Base64 is absent: check that first. An error of the details type
        /// `api_cleared_invoice` does not mean that ZATCA rejected the invoice.
        pub fn match_cleared_invoice(
            &self,
            submitted: &SignedInvoice,
        ) -> Result<Box<ClearedInvoice>, Box<BindingError>> {
            boundary(|| {
                let submitted = submitted
                    .0
                    .as_ref()
                    .ok_or_else(|| local_error(1, "signed invoice has been consumed"))?;
                self.0
                    .match_cleared_invoice(submitted)
                    .map(|v| Box::new(ClearedInvoice(v)))
                    .map_err(core_error)
            })
        }
        // A fallible optional string is an `x_present`/`x` pair: Diplomat cannot
        // express `Result<Option<()>, E>`. The generated facades merge the pair
        // into one nullable string and hide `x_present`; raw `x` fails when absent.
        /// Whether the response carries a cleared invoice.
        pub fn cleared_invoice_xml_present(&self) -> bool {
            self.0.cleared_invoice_base64().is_some()
        }
        /// The decoded cleared invoice, or null when the response has none.
        /// Fails when the content is not base64-encoded UTF-8 text without NUL.
        pub fn cleared_invoice_xml(
            &self,
            out: &mut DiplomatWrite,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let xml = self
                    .0
                    .cleared_invoice_xml()
                    .map_err(core_error)?
                    .ok_or_else(|| local_error(1, "response has no cleared invoice"))?;
                write(xml, out)
            })
        }
        pub fn validation_results(&self) -> Result<Box<ValidationResults>, Box<BindingError>> {
            boundary(|| {
                Ok(Box::new(ValidationResults(
                    self.0.validation_results().clone(),
                )))
            })
        }
        pub fn cleared_invoice_base64(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.cleared_invoice_base64(), out)
        }
        /// The parsed `reportingStatus`, or null when the response has none.
        pub fn reporting_status(&self) -> Option<ReportingStatus> {
            self.0.reporting_status().map(Into::into)
        }
        /// The `reportingStatus` exactly as ZATCA sent it, or null when absent.
        pub fn reporting_status_raw(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.reporting_status().map(|v| v.as_str()), out)
        }
        /// The parsed `clearanceStatus`, or null when the response has none.
        pub fn clearance_status(&self) -> Option<ClearanceStatus> {
            self.0.clearance_status().map(Into::into)
        }
        /// The `clearanceStatus` exactly as ZATCA sent it, or null when absent.
        pub fn clearance_status_raw(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.clearance_status().map(|v| v.as_str()), out)
        }
        pub fn qr_seller_status(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.qr_seller_status(), out)
        }
        pub fn qr_buyer_status(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.qr_buyer_status(), out)
        }
    }
    impl ValidationResults {
        /// The parsed overall status, or null when the response has none.
        pub fn status(&self) -> Option<ValidationStatus> {
            self.0.status().map(Into::into)
        }
        /// The overall status exactly as ZATCA sent it, or null when absent.
        pub fn status_raw(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.status().map(|v| v.as_str()), out)
        }
        pub fn info_len(&self) -> usize {
            match self.0.info_messages() {
                fatoora_core::api::MessageList::One(_) => 1,
                fatoora_core::api::MessageList::Many(values) => values.len(),
                fatoora_core::api::MessageList::Empty => 0,
            }
        }
        pub fn info_message(
            &self,
            index: usize,
        ) -> Result<Box<ValidationMessage>, Box<BindingError>> {
            boundary(|| {
                let value = match self.0.info_messages() {
                    fatoora_core::api::MessageList::One(value) => (index == 0).then_some(value),
                    fatoora_core::api::MessageList::Many(values) => values.get(index),
                    fatoora_core::api::MessageList::Empty => None,
                };
                value
                    .cloned()
                    .map(|value| Box::new(ValidationMessage(value)))
                    .ok_or_else(|| local_error(1, "info message index out of range"))
            })
        }
        pub fn warning_len(&self) -> usize {
            self.0.warning_messages().len()
        }
        pub fn warning_message(
            &self,
            index: usize,
        ) -> Result<Box<ValidationMessage>, Box<BindingError>> {
            boundary(|| {
                self.0
                    .warning_messages()
                    .get(index)
                    .cloned()
                    .map(|value| Box::new(ValidationMessage(value)))
                    .ok_or_else(|| local_error(1, "warning message index out of range"))
            })
        }
        pub fn error_len(&self) -> usize {
            self.0.error_messages().len()
        }
        pub fn error_message(
            &self,
            index: usize,
        ) -> Result<Box<ValidationMessage>, Box<BindingError>> {
            boundary(|| {
                self.0
                    .error_messages()
                    .get(index)
                    .cloned()
                    .map(|value| Box::new(ValidationMessage(value)))
                    .ok_or_else(|| local_error(1, "error message index out of range"))
            })
        }
    }
    impl ValidationMessage {
        /// The parsed message `type`, or null when the message has none.
        pub fn message_type(&self) -> Option<MessageType> {
            self.0.message_type().map(Into::into)
        }
        /// The message `type` exactly as ZATCA sent it, or null when absent.
        pub fn message_type_raw(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.message_type().map(|v| v.as_str()), out)
        }
        pub fn code(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.code(), out)
        }
        pub fn category(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.category(), out)
        }
        pub fn message(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.message(), out)
        }
        /// The parsed message `status`, or null when the message has none.
        pub fn status(&self) -> Option<ValidationStatus> {
            self.0.status().map(Into::into)
        }
        /// The message `status` exactly as ZATCA sent it, or null when absent.
        pub fn status_raw(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.status().map(|v| v.as_str()), out)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ffi::*, run};
    use crate::common::ffi::Environment;
    use crate::common::test_support::{optional_written, written};

    fn cleared_xml(response: &ValidationResponse) -> Result<Option<String>, i32> {
        if !response.cleared_invoice_xml_present() {
            return Ok(None);
        }
        let mut result = Ok(());
        let xml = written(|o| result = response.cleared_invoice_xml(o));
        result.map(|()| Some(xml)).map_err(|error| error.code())
    }

    #[test]
    fn blocking_adapter_supports_nested_runtime_and_contains_panics() {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        runtime.block_on(async {
            assert_eq!(run(async { Ok(42) }).ok(), Some(42));
            let error = run::<()>(async { panic!("HTTP operation panic") })
                .err()
                .unwrap();
            assert_eq!(error.code(), 9);
            assert_eq!(run(async { Ok(43) }).ok(), Some(43));
        });
    }

    #[test]
    fn credentials_validate_environment_utf8_nul_and_optional_id() {
        assert!(ProductionCsid::new(Environment::NonProduction, None, b"\xff", b"secret").is_err());
        assert!(
            ComplianceCsid::new(
                Environment::NonProduction,
                Some(b"id\0bad"),
                b"token",
                b"secret"
            )
            .is_err()
        );
        let absent = ComplianceCsid::new(Environment::Simulation, None, b"token", b"secret")
            .ok()
            .unwrap();
        let empty = ProductionCsid::new(Environment::Production, Some(b""), b"token", b"secret")
            .ok()
            .unwrap();
        assert_eq!(absent.env().ok(), Some(Environment::Simulation));
        assert!(optional_written(|o| absent.request_id(o)).is_none());
        assert_eq!(empty.env().ok(), Some(Environment::Production));
        assert_eq!(optional_written(|o| empty.request_id(o)).unwrap(), "");
    }

    #[test]
    fn detached_response_cannot_claim_acceptance_and_children_are_owned() {
        let response = ValidationResponse(
            serde_json::from_value(serde_json::json!({
                "http_status": 200,
                "reportingStatus": "REPORTED",
                "validationResults": {
                    "status": "PASS",
                    "infoMessages": {"code":"INFO", "message":"retained"},
                    "warningMessages": [{"code":"WARN"}],
                    "errorMessages": []
                }
            }))
            .unwrap(),
        );
        assert_eq!(response.http_status(), None);
        assert!(matches!(response.outcome(), InvoiceOutcome::Unknown));
        assert_eq!(response.ensure_accepted().err().unwrap().code(), 10);
        let results = response.validation_results().ok().unwrap();
        drop(response);
        assert_eq!(results.info_len(), 1);
        assert_eq!(results.warning_len(), 1);
        assert_eq!(results.error_len(), 0);
        assert!(results.info_message(1).is_err());
        assert!(results.warning_message(usize::MAX).is_err());
        assert!(results.error_message(0).is_err());
        let message = results.info_message(0).ok().unwrap();
        drop(results);
        assert_eq!(
            optional_written(|o| message.message(o)).unwrap(),
            "retained"
        );
    }

    #[test]
    fn response_keeps_nul_text_and_rejects_invalid_cleared_xml() {
        for encoded in ["", "!!!", "AA==", "/w=="] {
            let response = ValidationResponse(
                serde_json::from_value(serde_json::json!({
                    "validationResults": {}, "clearedInvoice": encoded
                }))
                .unwrap(),
            );
            assert!(response.cleared_invoice_xml_present());
            assert_eq!(cleared_xml(&response), Err(3));
        }
        let response = ValidationResponse(
            serde_json::from_value(serde_json::json!({
                "validationResults": {}, "reportingStatus": "REPORTED\u{0000}"
            }))
            .unwrap(),
        );
        // Nullable strings carry NUL as-is; only the C facade rejects it.
        assert_eq!(
            optional_written(|o| response.reporting_status_raw(o)).as_deref(),
            Some("REPORTED\0")
        );
        assert_eq!(response.reporting_status(), Some(ReportingStatus::Unknown));
        assert!(!response.cleared_invoice_xml_present());
        assert_eq!(cleared_xml(&response), Ok(None));
        let mut result = Ok(());
        written(|o| result = response.cleared_invoice_xml(o));
        assert_eq!(result.err().unwrap().code(), 1);
    }

    #[test]
    fn message_shapes_preserve_order_fields_and_owned_values() {
        let message = serde_json::json!({
            "type":"WARNING", "code":"BR-KSA-07", "category":"KSA",
            "message":"ملاحظة", "status":"WARNING"
        });
        for info in [
            serde_json::Value::Null,
            serde_json::json!([]),
            message.clone(),
            serde_json::json!([message, {"code":"SECOND"}]),
        ] {
            let expected_len = match &info {
                serde_json::Value::Null => 0,
                serde_json::Value::Array(v) => v.len(),
                _ => 1,
            };
            let response = ValidationResponse(serde_json::from_value(serde_json::json!({
                "validationResults":{"status":"ERROR", "infoMessages":info, "errorMessages":[message]}
            })).unwrap());
            let results = response.validation_results().ok().unwrap();
            drop(response);
            assert_eq!(results.status(), Some(ValidationStatus::Error));
            assert_eq!(
                optional_written(|o| results.status_raw(o)).unwrap(),
                "ERROR"
            );
            assert_eq!(results.info_len(), expected_len);
            assert_eq!(results.error_len(), 1);
            assert_eq!(results.info_message(expected_len).err().unwrap().code(), 1);
            assert_eq!(results.info_message(usize::MAX).err().unwrap().code(), 1);
            if expected_len > 0 {
                let info = results.info_message(0).ok().unwrap();
                assert_eq!(optional_written(|o| info.code(o)).unwrap(), "BR-KSA-07");
            }
            if expected_len == 2 {
                let info = results.info_message(1).ok().unwrap();
                assert_eq!(optional_written(|o| info.code(o)).unwrap(), "SECOND");
            }
            let error = results.error_message(0).ok().unwrap();
            drop(results);
            assert_eq!(error.message_type(), Some(MessageType::Warning));
            assert_eq!(
                optional_written(|o| error.message_type_raw(o)).unwrap(),
                "WARNING"
            );
            assert_eq!(optional_written(|o| error.code(o)).unwrap(), "BR-KSA-07");
            assert_eq!(optional_written(|o| error.category(o)).unwrap(), "KSA");
            assert_eq!(optional_written(|o| error.message(o)).unwrap(), "ملاحظة");
            assert_eq!(error.status(), Some(ValidationStatus::Warning));
            assert_eq!(
                optional_written(|o| error.status_raw(o)).unwrap(),
                "WARNING"
            );
        }
    }

    #[test]
    fn clearance_payload_and_statuses_preserve_absent_and_empty_values() {
        use base64ct::{Base64, Encoding};
        let xml = "<?xml version=\"1.0\"?>\n<Invoice>  العربية  </Invoice>\n";
        let encoded = Base64::encode_string(xml.as_bytes());
        let response = ValidationResponse(
            serde_json::from_value(serde_json::json!({
                "validationResults":{}, "clearanceStatus":"CLEARED", "clearedInvoice":encoded,
                "qrSellertStatus":"", "qrBuyertStatus":"PASS"
            }))
            .unwrap(),
        );
        let decoded = cleared_xml(&response).unwrap().unwrap();
        assert_eq!(
            optional_written(|o| response.cleared_invoice_base64(o)).unwrap(),
            encoded
        );
        assert_eq!(response.clearance_status(), Some(ClearanceStatus::Cleared));
        assert_eq!(
            optional_written(|o| response.clearance_status_raw(o)).unwrap(),
            "CLEARED"
        );
        assert!(response.reporting_status().is_none());
        assert!(optional_written(|o| response.reporting_status_raw(o)).is_none());
        assert_eq!(
            optional_written(|o| response.qr_seller_status(o)).unwrap(),
            ""
        );
        assert_eq!(
            optional_written(|o| response.qr_buyer_status(o)).unwrap(),
            "PASS"
        );
        drop(response);
        assert_eq!(decoded, xml);
    }

    #[test]
    fn unrecognized_statuses_round_trip_verbatim() {
        let response = ValidationResponse(
            serde_json::from_value(serde_json::json!({
                "reportingStatus": "reported ",
                "clearanceStatus": "",
                "validationResults": {
                    "status": "PARTIAL",
                    "errorMessages": [{"type": "Notice", "status": "WARN"}]
                }
            }))
            .unwrap(),
        );
        let text = |f: &dyn Fn(&mut diplomat_runtime::DiplomatWrite) -> Option<()>| {
            optional_written(f).unwrap()
        };
        assert_eq!(text(&|o| response.reporting_status_raw(o)), "reported ");
        assert_eq!(response.reporting_status(), Some(ReportingStatus::Unknown));
        assert_eq!(text(&|o| response.clearance_status_raw(o)), "");
        assert_eq!(response.clearance_status(), Some(ClearanceStatus::Unknown));
        let results = response.validation_results().ok().unwrap();
        assert_eq!(text(&|o| results.status_raw(o)), "PARTIAL");
        assert_eq!(results.status(), Some(ValidationStatus::Unknown));
        let message = results.error_message(0).ok().unwrap();
        assert_eq!(text(&|o| message.message_type_raw(o)), "Notice");
        assert_eq!(message.message_type(), Some(MessageType::Unknown));
        assert_eq!(text(&|o| message.status_raw(o)), "WARN");
        assert_eq!(message.status(), Some(ValidationStatus::Unknown));
    }

    #[test]
    fn known_statuses_map_to_named_variants() {
        let response = ValidationResponse(
            serde_json::from_value(serde_json::json!({
                "reportingStatus": "NOT_REPORTED",
                "clearanceStatus": "NOT_CLEARED",
                "validationResults": {
                    "status": "PASS",
                    "errorMessages": [
                        {"type": "INFO", "status": "PASS"},
                        {"type": "ERROR", "status": "ERROR"},
                        {}
                    ]
                }
            }))
            .unwrap(),
        );
        assert_eq!(
            response.reporting_status(),
            Some(ReportingStatus::NotReported)
        );
        assert_eq!(
            response.clearance_status(),
            Some(ClearanceStatus::NotCleared)
        );
        let results = response.validation_results().ok().unwrap();
        assert_eq!(results.status(), Some(ValidationStatus::Pass));
        let info = results.error_message(0).ok().unwrap();
        assert_eq!(info.message_type(), Some(MessageType::Info));
        assert_eq!(info.status(), Some(ValidationStatus::Pass));
        let error = results.error_message(1).ok().unwrap();
        assert_eq!(error.message_type(), Some(MessageType::Error));
        assert_eq!(error.status(), Some(ValidationStatus::Error));
        let empty = results.error_message(2).ok().unwrap();
        assert!(empty.message_type().is_none());
        assert!(empty.status().is_none());
        assert!(optional_written(|o| empty.message_type_raw(o)).is_none());
    }
}
