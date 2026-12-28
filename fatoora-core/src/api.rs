//! ZATCA HTTP API client and response types.
use crate::{
    certificate::{Certificate, CertificateError},
    config::{Config, Environment},
    csr::Csr,
    invoice::SignedInvoice,
};
#[cfg(not(target_arch = "wasm32"))]
use reqwest::Client;
mod cleared;
pub use cleared::{ClearedInvoice, ClearedInvoiceProblem};
mod client;
pub use client::{ClientConfigProblem, ZatcaClientBuilder};
mod http_response;
pub use http_response::HttpResponse;
mod prepared;
pub use prepared::{
    ComplianceRequest, HttpRequest, InvoiceRequest, ProductionRequest, RenewalRequest,
    RenewalResponseProblem,
};
pub(crate) use prepared::{redact, redacted_text};
mod response;
#[cfg(test)]
use response::read_validation_response;
pub use response::{
    ClearanceStatus, HttpResponseError, InvoiceOperation, InvoiceOutcome, MessageType,
    ReportingStatus, ValidationStatus,
};
use serde::{Deserialize, Serialize};
use std::marker::PhantomData;
use thiserror::Error;

/// Errors returned by the ZATCA API client.
#[derive(Error, Debug)]
#[non_exhaustive]
pub enum ZatcaError {
    /// A non-success HTTP response. Duplicate invoice submissions are not
    /// errors; they decode to [`InvoiceOutcome::Duplicate`].
    #[error("ZATCA returned HTTP {0}")]
    Response(Box<HttpResponseError>),
    /// ZATCA answered a clearance request with HTTP 303 and its message that clearance is
    /// disabled. The invoice is neither cleared nor reported. Send the same signed invoice with
    /// [`ZatcaClient::report_standard_invoice`]; the client never does that on its own.
    ///
    /// Only the English message is recognised. Any other HTTP 303 is [`Self::Response`], because
    /// another server can redirect too. To see this error in the sandbox, use
    /// [`ZatcaClientBuilder::disable_sandbox_clearance`].
    #[error("ZATCA did not clear the invoice: clearance is disabled (HTTP {0})")]
    ClearanceDisabled(Box<HttpResponseError>),
    /// A successful HTTP response whose body could not be decoded.
    #[error("Invalid ZATCA response (HTTP {response}): {message}")]
    ResponseDecode {
        /// The HTTP response whose body failed to decode.
        response: Box<HttpResponseError>,
        /// Description of the decoding failure.
        message: String,
    },
    /// The body of a successful HTTP response is not UTF-8 text, so it is not read as
    /// JSON.
    #[error("Invalid ZATCA response (HTTP {0}): the body is not UTF-8 text")]
    ResponseEncoding(Box<HttpResponseError>),
    /// The response headers arrived but the body could not be read, and the status alone
    /// does not say enough. ZATCA, or a gateway before it, answered the request.
    #[error("Failed to read ZATCA response (HTTP {http_status}): {message}")]
    ResponseRead {
        /// HTTP status code of the response.
        http_status: u16,
        /// Description of the read failure.
        message: String,
    },
    /// The response body is larger than
    /// [`ZatcaClientBuilder::max_response_bytes`]. ZATCA received the
    /// request. For an invoice, send the same signed XML again with a higher limit.
    #[error("ZATCA response (HTTP {http_status}) is larger than {limit} bytes")]
    ResponseTooLarge {
        /// HTTP status code of the response.
        http_status: u16,
        /// The limit, in bytes.
        limit: usize,
    },
    /// The endpoint response does not establish acceptance of this operation.
    #[error("ZATCA response does not confirm acceptance")]
    NotAccepted(Box<ValidationResponse>),
    /// The cleared invoice in a response cannot be read, or is not the submitted one. It does
    /// not mean that ZATCA rejected the invoice.
    #[error("Cleared invoice check failed: {problem}")]
    ClearedInvoice {
        /// HTTP status code of the response, when known.
        http_status: Option<u16>,
        /// What is wrong with the cleared invoice.
        #[source]
        problem: ClearedInvoiceProblem,
    },
    /// No connection was made: the DNS lookup, the connection or the TLS handshake
    /// failed or took too long. Nothing was sent.
    #[error("Could not connect: {0}")]
    ConnectFailed(String),
    /// No response arrived: the connection broke or the request timed out. ZATCA may or
    /// may not have received it.
    #[error("Network error: {0}")]
    NetworkError(String),
    /// The number given to a decoder as the HTTP status is not one.
    #[error("Invalid response from ZATCA: {0}")]
    InvalidResponse(String),
    /// A renewal response does not establish which credentials it has. The error
    /// never has the credentials: to keep the body, use [`ZatcaClient::send`].
    #[error("Renewal response (HTTP {http_status}) is not usable: {problem}")]
    RenewalResponse {
        /// HTTP status code of the response.
        http_status: u16,
        /// What is wrong with the response.
        #[source]
        problem: RenewalResponseProblem,
    },
    /// A request with an OTP, for first credentials or for a renewal, got no complete answer:
    /// none at all, or one whose body broke off or is larger than the limit. ZATCA may have
    /// issued credentials, which are lost. The error never has them: to keep the body, use
    /// [`ZatcaClient::send`].
    ///
    /// Sending the same request again does not help, and
    /// [`is_transient`](Self::is_transient) and
    /// [`should_resend_to_confirm`](Self::should_resend_to_confirm) are `false`: ZATCA
    /// takes an OTP once, also for a request that failed. Get a new OTP, and use a new CSR if
    /// ZATCA says that it had the old one before. After a renewal, the old credentials may be
    /// revoked: the device list of the Fatoora portal shows the state of the device.
    #[error("No complete answer to a request for credentials{}: {message}", in_status(*.http_status))]
    CredentialsResponseLost {
        /// HTTP status code of the response, or `None` if none arrived.
        http_status: Option<u16>,
        /// Why there is no complete answer.
        message: String,
    },
    /// A CSID endpoint returned HTTP 401; carries the parsed (or synthesized) body.
    #[error("Unauthorized: {0:?}")]
    Unauthorized(UnauthorizedResponse),
    /// A CSID endpoint returned an HTTP 5xx status; carries the parsed (or
    /// synthesized) body.
    #[error("Server error: {0:?}")]
    ServerError(ServerErrorResponse),
    /// The HTTP client or the request could not be built. Nothing was sent.
    #[error("HTTP client error: {0}")]
    Http(String),
    /// The request does not fit the client, credentials or invoice. Nothing was sent.
    #[error("Client state error: {0}")]
    ClientState(#[source] ClientStateProblem),
    /// A setting of the client cannot be used, such as a timeout of zero. Nothing
    /// was sent.
    #[error("Invalid client configuration: {0}")]
    ClientConfig(#[source] ClientConfigProblem),
}

fn in_status(http_status: Option<u16>) -> String {
    http_status.map_or_else(String::new, |status| format!(" (HTTP {status})"))
}

/// Why a request does not fit, in [`ZatcaError::ClientState`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ClientStateProblem {
    /// The credentials belong to another environment than the client.
    EnvironmentMismatch,
    /// The request was prepared by a client with another endpoint.
    EndpointMismatch,
    /// The compliance credentials have no request ID to exchange.
    MissingRequestId,
    /// [`ZatcaClient::report_simplified_invoice`] only takes simplified invoices.
    InvoiceNotSimplified,
    /// [`ZatcaClient::clear_standard_invoice`] and [`ZatcaClient::report_standard_invoice`]
    /// only take standard invoices.
    InvoiceNotStandard,
    /// ZATCA's messages are in English (`en`) or Arabic (`ar`). The `accept_language` is
    /// neither of them.
    UnsupportedLanguage,
}

impl std::fmt::Display for ClientStateProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::EnvironmentMismatch => "CSID environment mismatch",
            Self::EndpointMismatch => "the request was prepared for another endpoint",
            Self::MissingRequestId => "Missing compliance request_id",
            Self::InvoiceNotSimplified => {
                "the invoice is a standard invoice, but this request only takes simplified ones"
            }
            Self::InvoiceNotStandard => {
                "the invoice is a simplified invoice, but this request only takes standard ones"
            }
            Self::UnsupportedLanguage => "the language of the messages must be `en` or `ar`",
        })
    }
}

impl std::error::Error for ClientStateProblem {}

impl ZatcaError {
    /// The HTTP status of the response, or `None` if none arrived. It is never read from
    /// the body.
    pub fn http_status(&self) -> Option<u16> {
        match self {
            Self::Response(response)
            | Self::ClearanceDisabled(response)
            | Self::ResponseEncoding(response)
            | Self::ResponseDecode { response, .. } => Some(response.http_status()),
            Self::ResponseRead { http_status, .. }
            | Self::ResponseTooLarge { http_status, .. }
            | Self::RenewalResponse { http_status, .. } => Some(*http_status),
            Self::NotAccepted(response) => response.http_status(),
            Self::ClearedInvoice { http_status, .. }
            | Self::CredentialsResponseLost { http_status, .. } => *http_status,
            Self::Unauthorized(_) => Some(401),
            Self::ServerError(response) => response.http_status,
            _ => None,
        }
    }

    /// Whether the request certainly never left: it could not be built, it does not fit
    /// the client, or no connection was made.
    ///
    /// `false` does **not** mean that ZATCA received it. If
    /// [`http_status`](Self::http_status) is `Some`, it was answered. Otherwise nobody
    /// knows, as after a timeout.
    ///
    /// An error of [`ClearedInvoice::verify_signature`] is not about a request: it has no
    /// status, and this is `false`.
    pub fn is_unsent(&self) -> bool {
        matches!(
            self,
            Self::ConnectFailed(_) | Self::Http(_) | Self::ClientState(_) | Self::ClientConfig(_)
        )
    }

    /// Whether the same request may succeed later without a change: a failed or broken
    /// connection, a timeout, an unread response body, HTTP 429, or HTTP 5xx.
    ///
    /// It says nothing about what happened to this request. For an invoice submission,
    /// ZATCA may already have accepted the invoice, unless
    /// [`is_unsent`](Self::is_unsent) is `true`. That is also possible for some errors that are
    /// not transient: see [`should_resend_to_confirm`](Self::should_resend_to_confirm).
    /// Resend the exact same signed XML. ZATCA detects a repeated clearance or report of a
    /// simplified invoice and answers with [`InvoiceOutcome::Duplicate`]. A copy that you sign
    /// again keeps the hash, but it is not the document that ZATCA may already have.
    /// The client never retries on its own.
    ///
    /// A request with an OTP is different, for first credentials or for a renewal. ZATCA
    /// takes an OTP once, also for a request that failed, so do not count on the same request
    /// working later. This is `false` for every such request that left, also after HTTP 429 or
    /// 5xx: wait if there is a [`retry_after`](Self::retry_after), and get a new OTP before you
    /// ask again. Without a complete answer the error is
    /// [`CredentialsResponseLost`](Self::CredentialsResponseLost).
    ///
    /// After a renewal without a complete answer, the new credentials are lost with it, and
    /// the current ones may be gone too. They are expected to keep working if the lost answer
    /// was the HTTP 428 that asks for compliance checks. If it was the final answer, ZATCA has
    /// revoked them. The device list of the Fatoora portal shows the state of the device.
    pub fn is_transient(&self) -> bool {
        match self {
            Self::ConnectFailed(_) | Self::NetworkError(_) | Self::ResponseRead { .. } => true,
            Self::ServerError(response) => !response.had_otp,
            Self::Response(response) => {
                !response.had_otp && matches!(response.http_status(), 429 | 500..=599)
            }
            _ => false,
        }
    }

    /// Whether ZATCA may have the invoice of this request, and sending the same signed XML
    /// again is the way to find out: no answer arrived, it was HTTP 429 or 5xx, or it was
    /// successful but broke off, is too large, cannot be read, or does not clearly say what
    /// ZATCA decided.
    ///
    /// For a simplified invoice or a clearance, the second answer is
    /// [`InvoiceOutcome::Duplicate`] if ZATCA had the invoice already. What a repeated
    /// [`report_standard_invoice`](ZatcaClient::report_standard_invoice) gets is not confirmed:
    /// an HTTP 409 can mean that the invoice was already reported, so read its message, or ask
    /// ZATCA. ZATCA only recognises a duplicate for 24 hours: ask ZATCA about an older one.
    ///
    /// For [`ResponseTooLarge`](Self::ResponseTooLarge), raise the limit first, or you get the
    /// same error again. The client never sends anything again on its own.
    ///
    /// `false` does **not** mean that the outcome is known, or that there is nothing to send:
    /// - An [unsent](Self::is_unsent) request has nothing to confirm. Send it later if it
    ///   [is transient](Self::is_transient).
    /// - A standard invoice that was reported with HTTP 409 may be reported already, but
    ///   sending it again does not settle that. Read the message, or ask ZATCA.
    /// - After HTTP 401 or 403, fix the credentials first.
    /// - After HTTP 303, 400 or 409 without its whole body
    ///   ([`ResponseRead`](Self::ResponseRead), [`ResponseTooLarge`](Self::ResponseTooLarge)),
    ///   the message is lost, and with it what ZATCA decided: HTTP 400 alone does not prove a
    ///   rejection. Send the same request once more to get it:
    ///   [`is_transient`](Self::is_transient) is `true` if the body broke off. An incomplete
    ///   answer is never decoded to an outcome, so the HTTP 409 for a simplified invoice
    ///   that was already reported is [`InvoiceOutcome::Duplicate`] only on that second,
    ///   complete answer.
    ///
    /// Only ask about the error of a report or a clearance. A timeout is `true` for a compliance
    /// check and for the exchange for production credentials too. It is `false` for every
    /// request with an OTP.
    ///
    /// # Examples
    /// The example is the answer for one error, not a retry policy. A queue also needs a limit
    /// on the attempts, a pause between them ([`retry_after`](Self::retry_after) if ZATCA gave
    /// one), the time of the first attempt, because of the 24 hours above, and the earlier
    /// attempts without an answer: one of them may have reached ZATCA, whatever a later
    /// attempt says.
    /// ```rust
    /// use fatoora_core::api::ZatcaError;
    ///
    /// /// Whether this error alone asks for the same signed XML once more.
    /// fn send_again(error: &ZatcaError) -> bool {
    ///     error.should_resend_to_confirm() || error.is_transient()
    /// }
    /// assert!(send_again(&ZatcaError::NetworkError("timed out".into())));
    /// ```
    pub fn should_resend_to_confirm(&self) -> bool {
        match self {
            Self::NetworkError(_) => true,
            Self::ResponseDecode { response, .. } | Self::ResponseEncoding(response) => {
                !response.had_otp
            }
            // A refusal is one without its message too.
            Self::ResponseRead { http_status, .. } | Self::ResponseTooLarge { http_status, .. } => {
                response::leaves_outcome_open(*http_status)
            }
            Self::Response(_) => self.is_transient(),
            Self::NotAccepted(response) => response.should_resend_to_confirm(),
            _ => false,
        }
    }

    /// What ZATCA decided about the invoice, if this error is an answer of ZATCA that the
    /// library could read. It is the same value as [`ValidationResponse::outcome`], so that a
    /// rejection is found in one way, whether it came as a response or as an error:
    ///
    /// - A rejection with HTTP 200 is a response with the outcome
    ///   [`Rejected`](InvoiceOutcome::Rejected). So is the [`NotAccepted`](Self::NotAccepted)
    ///   that [`ValidationResponse::ensure_accepted`] makes of it.
    /// - A rejection with HTTP 400 is the error [`Response`](Self::Response), and its outcome
    ///   is `Rejected` too.
    ///
    /// [`Unknown`](InvoiceOutcome::Unknown) means that ZATCA answered and did not clearly say
    /// what it decided, for example an HTTP 400 without a status of the invoice, or with a
    /// status that says that it is accepted. An error status never gives
    /// [`Accepted`](InvoiceOutcome::Accepted). `None` means
    /// that there is no answer about the invoice to read: nothing arrived, the answer broke
    /// off, or it had another error status than 400, whatever its body says. HTTP 401 is about
    /// the credentials, and after HTTP 429 or 5xx ZATCA may have the invoice. Ask
    /// [`should_resend_to_confirm`](Self::should_resend_to_confirm) and
    /// [`is_transient`](Self::is_transient) then. Only ask about the error of a report, a
    /// clearance or a compliance check.
    ///
    /// ```rust
    /// use fatoora_core::api::{HttpResponse, InvoiceOperation, InvoiceOutcome, ValidationResponse};
    ///
    /// /// The verdict on an invoice, from a response or from an error.
    /// fn verdict(result: &Result<ValidationResponse, fatoora_core::api::ZatcaError>) -> Option<InvoiceOutcome> {
    ///     match result {
    ///         Ok(response) => Some(response.outcome()),
    ///         Err(error) => error.outcome(),
    ///     }
    /// }
    ///
    /// let operation = InvoiceOperation::Reporting;
    /// let body = br#"{"reportingStatus":"NOT_REPORTED","validationResults":{"status":"ERROR"}}"#;
    /// for status in [200, 400] {
    ///     let result = ValidationResponse::decode_response(operation, &HttpResponse::new(status, [], body));
    ///     assert_eq!(verdict(&result), Some(InvoiceOutcome::Rejected));
    /// }
    /// ```
    pub fn outcome(&self) -> Option<InvoiceOutcome> {
        match self {
            // Another status is about the request, such as the credentials of an HTTP 401.
            Self::Response(response) if response.http_status() == 400 => {
                Some(response.validation_response()?.outcome())
            }
            Self::NotAccepted(response) => Some(response.outcome()),
            _ => None,
        }
    }

    /// How long the server asked to wait, for an HTTP error with a `Retry-After` header:
    /// see [`HttpResponse::retry_after`].
    ///
    /// Only [`Response`](Self::Response), [`ClearanceDisabled`](Self::ClearanceDisabled) and
    /// [`ServerError`](Self::ServerError) keep the value. The other errors about a response,
    /// such as [`ResponseRead`](Self::ResponseRead) and [`NotAccepted`](Self::NotAccepted),
    /// give `None` even if the header was sent. [`HttpResponse::retry_after`] has it for
    /// every response, so read it there if you send prepared requests.
    pub fn retry_after(&self) -> Option<std::time::Duration> {
        match self {
            Self::Response(response) | Self::ClearanceDisabled(response) => response.retry_after,
            Self::ServerError(response) => response.retry_after,
            _ => None,
        }
    }

    /// The error of a request with an OTP, which cannot be sent again. An answer that did not
    /// arrive completely is lost.
    pub(crate) fn of_otp_request(mut self) -> Self {
        match &mut self {
            Self::Response(response)
            | Self::ResponseEncoding(response)
            | Self::ResponseDecode { response, .. } => response.had_otp = true,
            Self::ServerError(response) => response.had_otp = true,
            _ => {}
        }
        let (http_status, message) = match self {
            Self::NetworkError(message) => (None, message),
            Self::ResponseRead {
                http_status,
                message,
            } => (Some(http_status), message),
            Self::ResponseTooLarge { http_status, limit } => (
                Some(http_status),
                format!("the response is larger than {limit} bytes"),
            ),
            other => return other,
        };
        Self::CredentialsResponseLost {
            http_status,
            message,
        }
    }

    fn with_retry_after(mut self, wait: Option<std::time::Duration>) -> Self {
        match &mut self {
            Self::Response(response) | Self::ClearanceDisabled(response) => {
                response.retry_after = wait;
            }
            Self::ServerError(response) => response.retry_after = wait,
            _ => {}
        }
        self
    }

    /// A stable name for what went wrong, to store or to map to an error of your own API.
    ///
    /// It does not depend on the message, which can change in any release, and is finer than
    /// [`kind`](Self::kind). It is the `type` in [`Error::details_json`](crate::Error::details_json),
    /// so the bindings have the same names. A name is not changed or reused. New errors get new
    /// names, so treat a name that you do not know like any other error.
    ///
    /// | Code | Variant |
    /// | --- | --- |
    /// | `api_response` | [`Response`](Self::Response) |
    /// | `api_clearance_disabled` | [`ClearanceDisabled`](Self::ClearanceDisabled) |
    /// | `api_response_decode` | [`ResponseDecode`](Self::ResponseDecode) |
    /// | `api_response_encoding` | [`ResponseEncoding`](Self::ResponseEncoding) |
    /// | `api_response_read` | [`ResponseRead`](Self::ResponseRead) |
    /// | `api_response_too_large` | [`ResponseTooLarge`](Self::ResponseTooLarge) |
    /// | `api_credentials_response_lost` | [`CredentialsResponseLost`](Self::CredentialsResponseLost) |
    /// | `api_not_accepted` | [`NotAccepted`](Self::NotAccepted) |
    /// | `api_cleared_invoice` | [`ClearedInvoice`](Self::ClearedInvoice) |
    /// | `api_renewal_response` | [`RenewalResponse`](Self::RenewalResponse) |
    /// | `api_unauthorized` | [`Unauthorized`](Self::Unauthorized) |
    /// | `api_server` | [`ServerError`](Self::ServerError) |
    /// | `network` | [`ConnectFailed`](Self::ConnectFailed), [`NetworkError`](Self::NetworkError); [`is_unsent`](Self::is_unsent) tells them apart |
    /// | `invalid_response` | [`InvalidResponse`](Self::InvalidResponse) |
    /// | `http` | [`Http`](Self::Http) |
    /// | `client_state` | [`ClientState`](Self::ClientState) |
    /// | `client_config` | [`ClientConfig`](Self::ClientConfig) |
    ///
    /// ```rust
    /// use fatoora_core::api::ZatcaError;
    ///
    /// let error = ZatcaError::NetworkError("timed out".into());
    /// assert_eq!(error.code(), "network");
    /// ```
    pub fn code(&self) -> &'static str {
        match self {
            Self::Response(_) => "api_response",
            Self::ClearanceDisabled(_) => "api_clearance_disabled",
            Self::ResponseDecode { .. } => "api_response_decode",
            Self::ResponseEncoding(_) => "api_response_encoding",
            Self::ResponseRead { .. } => "api_response_read",
            Self::ResponseTooLarge { .. } => "api_response_too_large",
            Self::CredentialsResponseLost { .. } => "api_credentials_response_lost",
            Self::NotAccepted(_) => "api_not_accepted",
            Self::ClearedInvoice { .. } => "api_cleared_invoice",
            Self::RenewalResponse { .. } => "api_renewal_response",
            Self::Unauthorized(_) => "api_unauthorized",
            Self::ServerError(_) => "api_server",
            Self::ConnectFailed(_) | Self::NetworkError(_) => "network",
            Self::InvalidResponse(_) => "invalid_response",
            Self::Http(_) => "http",
            Self::ClientState(_) => "client_state",
            Self::ClientConfig(_) => "client_config",
        }
    }

    /// Shared classification used by bindings.
    pub fn kind(&self) -> crate::ErrorKind {
        match self {
            Self::Response(response) if response.http_status() == 401 => {
                crate::ErrorKind::Unauthorized
            }
            Self::Response(_) | Self::ClearanceDisabled(_) | Self::NotAccepted(_) => {
                crate::ErrorKind::Api
            }
            Self::ResponseDecode { .. }
            | Self::ResponseEncoding(_)
            | Self::ClearedInvoice { .. } => crate::ErrorKind::Parse,
            Self::ResponseRead { .. }
            | Self::ResponseTooLarge { .. }
            | Self::CredentialsResponseLost { .. } => crate::ErrorKind::Network,
            Self::ConnectFailed(_) | Self::NetworkError(_) => crate::ErrorKind::Network,
            Self::InvalidResponse(_) | Self::RenewalResponse { .. } => crate::ErrorKind::Parse,
            Self::Unauthorized(_) => crate::ErrorKind::Unauthorized,
            Self::ServerError(_) => crate::ErrorKind::Api,
            Self::Http(_) => crate::ErrorKind::Network,
            Self::ClientState(_) | Self::ClientConfig(_) => crate::ErrorKind::InvalidInput,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
/// Compliance (CCSID) token scope.
pub struct Compliance;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
/// Production (PCSID) token scope.
pub struct Production;

mod scope {
    /// What the credentials are for, as saved with them.
    pub trait Scope {
        const KIND: &'static str;
    }
    impl Scope for super::Compliance {
        const KIND: &'static str = "compliance";
    }
    impl Scope for super::Production {
        const KIND: &'static str = "production";
    }
}

/// ZATCA API client.
///
/// # Examples
/// ```rust,no_run
/// use fatoora_core::api::ZatcaClient;
/// use fatoora_core::config::Environment;
///
/// let client = ZatcaClient::new(Environment::NonProduction)?;
/// # let _ = client;
/// use fatoora_core::api::ZatcaError;
/// # Ok::<(), ZatcaError>(())
/// ```
pub struct ZatcaClient {
    config: Config,
    #[cfg(not(target_arch = "wasm32"))]
    _client: Client,
    base_url: String,
    timeout: std::time::Duration,
    connect_timeout: std::time::Duration,
    max_response_bytes: usize,
    sandbox_clearance_disabled: bool,
}

// Manual impl: the HTTP client could print its proxy.
impl std::fmt::Debug for ZatcaClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ZatcaClient")
            .field("config", &self.config)
            .field("endpoint", &self.base_url)
            .field("timeout", &self.timeout)
            .field("connect_timeout", &self.connect_timeout)
            .field("max_response_bytes", &self.max_response_bytes)
            .field(
                "sandbox_clearance_disabled",
                &self.sandbox_clearance_disabled,
            )
            .finish_non_exhaustive()
    }
}

/// API validation response.
///
/// Serialized, it has only ZATCA's fields: not the HTTP status or the operation, so
/// a deserialized one always has the outcome [`InvoiceOutcome::Unknown`]. To keep a
/// response, store the [`HttpResponse`] that it came from and decode that with
/// [`ValidationResponse::decode_response`].
///
/// `Debug` leaves out the cleared invoice.
///
/// A response that is dropped can be a rejection, so that is a warning:
/// ```compile_fail
/// #![deny(unused_must_use)]
/// use fatoora_core::api::{HttpResponse, InvoiceOperation, ValidationResponse, ZatcaError};
///
/// fn main() -> Result<(), ZatcaError> {
///     ValidationResponse::decode_response(InvoiceOperation::Reporting, &HttpResponse::new(200, [], b"{}"))?;
///     Ok(())
/// }
/// ```
#[derive(Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[must_use = "a response can be a rejection: call ensure_accepted() or check outcome()"]
pub struct ValidationResponse {
    // HTTP metadata is supplied by the client, never trusted from gateway JSON.
    #[serde(skip)]
    http_status: Option<u16>,
    #[serde(skip)]
    operation: Option<InvoiceOperation>,
    #[serde(rename = "clearedInvoice")]
    cleared_invoice: Option<String>,
    /// A clearance 208 had a body that may have the invoice, but could not be read.
    #[serde(skip)]
    cleared_invoice_unreadable: bool,
    #[serde(rename = "validationResults")]
    validation_results: ValidationResults,
    #[serde(rename = "reportingStatus")]
    reporting_status: Option<ReportingStatus>,
    #[serde(rename = "clearanceStatus")]
    clearance_status: Option<ClearanceStatus>,
    #[serde(rename = "qrSellertStatus")]
    qr_seller_status: Option<String>,
    #[serde(rename = "qrBuyertStatus")]
    qr_buyer_status: Option<String>,
}

// Manual impl: a derived `Debug` would print the cleared invoice.
impl std::fmt::Debug for ValidationResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let cleared = self.cleared_invoice.as_ref().map(|_| Redacted);
        f.debug_struct("ValidationResponse")
            .field("http_status", &self.http_status)
            .field("operation", &self.operation)
            .field("cleared_invoice", &cleared)
            .field("validation_results", &self.validation_results)
            .field("reporting_status", &self.reporting_status)
            .field("clearance_status", &self.clearance_status)
            .field("qr_seller_status", &self.qr_seller_status)
            .field("qr_buyer_status", &self.qr_buyer_status)
            .finish()
    }
}

impl ValidationResponse {
    /// Returns the info, warning and error messages reported by ZATCA.
    pub fn validation_results(&self) -> &ValidationResults {
        &self.validation_results
    }

    /// Returns the `reportingStatus` (e.g. [`ReportingStatus::Reported`]),
    /// present for reporting responses.
    pub fn reporting_status(&self) -> Option<&ReportingStatus> {
        self.reporting_status.as_ref()
    }

    /// Returns the `clearanceStatus` (e.g. [`ClearanceStatus::Cleared`]),
    /// present for clearance responses.
    pub fn clearance_status(&self) -> Option<&ClearanceStatus> {
        self.clearance_status.as_ref()
    }

    /// Returns the `qrSellertStatus` (sic) field from the response, if present.
    pub fn qr_seller_status(&self) -> Option<&str> {
        self.qr_seller_status.as_deref()
    }

    /// Returns the `qrBuyertStatus` (sic) field from the response, if present.
    pub fn qr_buyer_status(&self) -> Option<&str> {
        self.qr_buyer_status.as_deref()
    }
}

/// Validation results container.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ValidationResults {
    #[serde(rename = "infoMessages", default)]
    info_messages: MessageList,
    #[serde(rename = "warningMessages", default)]
    warning_messages: Vec<ValidationMessage>,
    #[serde(rename = "errorMessages", default)]
    error_messages: Vec<ValidationMessage>,
    #[serde(default)]
    status: Option<ValidationStatus>,
}

impl ValidationResults {
    /// Returns the informational messages (`infoMessages`). ZATCA may send one of them
    /// without a list: that is a slice of one here, and serializes as ZATCA sent it.
    pub fn info_messages(&self) -> &[ValidationMessage] {
        match &self.info_messages {
            MessageList::One(message) => std::slice::from_ref(message),
            MessageList::Many(messages) => messages,
            MessageList::Empty => &[],
        }
    }

    /// Returns the warning messages (`warningMessages`).
    pub fn warning_messages(&self) -> &[ValidationMessage] {
        &self.warning_messages
    }

    /// Returns the error messages (`errorMessages`).
    pub fn error_messages(&self) -> &[ValidationMessage] {
        &self.error_messages
    }

    /// Returns the overall validation status (`PASS`, `WARNING`, `ERROR`), if present.
    pub fn status(&self) -> Option<&ValidationStatus> {
        self.status.as_ref()
    }
}

/// Validation message.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ValidationMessage {
    #[serde(rename = "type")]
    message_type: Option<MessageType>,
    code: Option<String>,
    category: Option<String>,
    message: Option<String>,
    #[serde(default)]
    status: Option<ValidationStatus>,
}

impl ValidationMessage {
    /// Returns the message type (`type`: `INFO`, `WARNING`, `ERROR`), if present.
    pub fn message_type(&self) -> Option<&MessageType> {
        self.message_type.as_ref()
    }

    /// Returns the ZATCA rule or message code, if present.
    pub fn code(&self) -> Option<&str> {
        self.code.as_deref()
    }

    /// Returns the message category (e.g. `XSD_SCHEMA_ERROR`, `KSA`), if present.
    pub fn category(&self) -> Option<&str> {
        self.category.as_deref()
    }

    /// Returns the human-readable message text, if present.
    pub fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }

    /// Returns the per-message status (`PASS`, `WARNING`, `ERROR`), if present.
    pub fn status(&self) -> Option<&ValidationStatus> {
        self.status.as_ref()
    }
}

/// `infoMessages` in the form in which ZATCA sent it, to serialize it the same way.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(untagged)]
enum MessageList {
    One(ValidationMessage),
    Many(Vec<ValidationMessage>),
    /// The field is absent or `null`.
    #[default]
    Empty,
}

/// Unauthorized response body.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct UnauthorizedResponse {
    timestamp: Option<i64>,
    status: Option<u16>,
    error: Option<String>,
    message: Option<String>,
}

impl UnauthorizedResponse {
    /// Returns the `timestamp` field (as sent by the gateway), if present.
    pub fn timestamp(&self) -> Option<i64> {
        self.timestamp
    }

    /// Returns the HTTP status reported in the body, if present.
    pub fn status(&self) -> Option<u16> {
        self.status
    }

    /// Returns the short error label (e.g. `Unauthorized`), if present.
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    /// Returns the error message, or the raw body when it was not valid JSON.
    pub fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }
}

/// Server error response body.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ServerErrorResponse {
    // Not in the body: set by the decoder.
    #[serde(skip)]
    http_status: Option<u16>,
    #[serde(skip)]
    retry_after: Option<std::time::Duration>,
    #[serde(skip)]
    had_otp: bool,
    category: Option<String>,
    code: Option<String>,
    message: Option<String>,
}

impl ServerErrorResponse {
    /// Returns the error category, if present.
    pub fn category(&self) -> Option<&str> {
        self.category.as_deref()
    }

    /// Returns the error code (`ServerError` when the body was not valid JSON).
    pub fn code(&self) -> Option<&str> {
        self.code.as_deref()
    }

    /// Returns the error message, or the raw body when it was not valid JSON.
    pub fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }
}

/// CSID credentials used for API calls.
/// This is usually obtained after requesting a CSID from ZATCA.
/// ie. through [request_production_csid][ZatcaClient::request_production_csid] or [request_compliance_csid][ZatcaClient::request_compliance_csid].
/// But can also be constructed manually if you have the necessary values.
///
/// `Debug` hides the token and the secret. They are kept as ordinary `String`s and are
/// **not erased from memory** when the credentials are dropped; sending a request also
/// copies them into its headers.
///
/// # Saving and loading
/// Serialized credentials say what they are, in `kind`: `"compliance"` or `"production"`.
/// Loading them as the other type is an error, so compliance credentials are not taken for
/// production ones. Credentials that were saved before 0.9 have no `kind` and load as either
/// type: nothing in them says which they are. Save them again to add it.
///
/// That works in a format that names its fields, such as JSON. A format that does not, such
/// as `bincode`, cannot tell that the kind is missing and fails. Load old credentials in such
/// a format as [`LegacyCsidCredentials`].
///
/// ```rust
/// use fatoora_core::api::{ComplianceCsid, ProductionCsid};
/// use fatoora_core::config::Environment;
///
/// let compliance = ComplianceCsid::new(Environment::Simulation, Some("1".into()), "token", "secret");
/// let saved = serde_json::to_string(&compliance)?;
/// assert!(serde_json::from_str::<ComplianceCsid>(&saved).is_ok());
/// assert!(serde_json::from_str::<ProductionCsid>(&saved).is_err());
/// # Ok::<(), serde_json::Error>(())
/// ```
///
/// # Examples
/// ```rust
/// use fatoora_core::api::ComplianceCsid;
/// use fatoora_core::config::Environment;
///
/// let creds = ComplianceCsid::new(
///     Environment::NonProduction,
///     Some("1234567890123".to_string()), // requestID field
///     "TUlJQ1BUQ0NBZU9nQXdJQkFnS....",   // binarySecurityToken field
///     "Dehvg1fc8GF6Jwt5bOxXwC6en....",   // secret field
/// );
/// ```
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct CsidCredentials<T> {
    env: Environment,
    request_id: Option<String>,
    binary_security_token: String,
    secret: String,
    _marker: PhantomData<T>,
}

/// The saved form of [`CsidCredentials`]. `kind` is missing in credentials from before 0.9.
#[derive(Serialize, Deserialize)]
#[serde(rename = "CsidCredentials")]
struct SavedCredentials<S, K> {
    env: Environment,
    request_id: Option<S>,
    binary_security_token: S,
    secret: S,
    // COMPAT(1.0): credentials saved before 0.9 have no `kind`; make it required, and remove the
    // test of credentials without it.
    #[serde(default)]
    kind: Option<K>,
}

// COMPAT(1.0): bincode of credentials from before 0.9 only loads through this type; remove it.
/// Credentials as they were serialized before 0.9, without their kind.
///
/// Use it to load old credentials in a format that does not name its fields, such as
/// `bincode`: [`CsidCredentials`] cannot read those. You say what they are, because the record
/// does not. Save the result again, so that the next load checks the kind.
///
/// # Examples
/// ```rust
/// use fatoora_core::api::{LegacyCsidCredentials, ProductionCsid};
///
/// fn migrate(old: &str) -> Result<String, serde_json::Error> {
///     let legacy: LegacyCsidCredentials = serde_json::from_str(old)?;
///     // Your own records say that these are the production credentials.
///     let production: ProductionCsid = legacy.into_production();
///     serde_json::to_string(&production)
/// }
/// let old = r#"{"env":"Simulation","request_id":null,"binary_security_token":"t","secret":"s"}"#;
/// assert!(migrate(old)?.contains(r#""kind":"production""#));
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Clone, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename = "CsidCredentials")]
pub struct LegacyCsidCredentials {
    env: Environment,
    request_id: Option<String>,
    binary_security_token: String,
    secret: String,
}

impl LegacyCsidCredentials {
    /// These are compliance credentials.
    pub fn into_compliance(self) -> ComplianceCsid {
        self.into_credentials()
    }

    /// These are production credentials.
    pub fn into_production(self) -> ProductionCsid {
        self.into_credentials()
    }

    fn into_credentials<T>(self) -> CsidCredentials<T> {
        CsidCredentials::new(
            self.env,
            self.request_id,
            self.binary_security_token,
            self.secret,
        )
    }
}

impl std::fmt::Debug for LegacyCsidCredentials {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LegacyCsidCredentials")
            .field("env", &self.env)
            .field("request_id", &self.request_id)
            .finish_non_exhaustive()
    }
}

impl<T: scope::Scope> Serialize for CsidCredentials<T> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        SavedCredentials {
            env: self.env,
            request_id: self.request_id.as_deref(),
            binary_security_token: self.binary_security_token.as_str(),
            secret: self.secret.as_str(),
            kind: Some(T::KIND),
        }
        .serialize(serializer)
    }
}

impl<'de, T: scope::Scope> Deserialize<'de> for CsidCredentials<T> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::Error;
        let saved = SavedCredentials::<String, String>::deserialize(deserializer)?;
        match saved.kind.as_deref() {
            None => {}
            Some(kind) if kind == T::KIND => {}
            Some(kind @ ("compliance" | "production")) => {
                return Err(D::Error::custom(format_args!(
                    "these are {kind} credentials, not {} credentials",
                    T::KIND
                )));
            }
            // The value is not shown: a damaged record can have anything here.
            Some(_) => return Err(D::Error::custom("the kind of the credentials is not known")),
        }
        Ok(Self {
            env: saved.env,
            request_id: saved.request_id,
            binary_security_token: saved.binary_security_token,
            secret: saved.secret,
            _marker: PhantomData,
        })
    }
}

impl<T> CsidCredentials<T> {
    /// Create credential bundle for ZATCA requests.
    pub fn new(
        env: Environment,
        request_id: Option<String>,
        binary_security_token: impl Into<String>,
        secret: impl Into<String>,
    ) -> Self {
        Self {
            env,
            request_id,
            binary_security_token: binary_security_token.into(),
            secret: secret.into(),
            _marker: PhantomData,
        }
    }

    /// Returns the environment these credentials were issued for.
    pub fn env(&self) -> Environment {
        self.env
    }

    /// Returns the ZATCA `requestID`, required to exchange a compliance CSID
    /// for a production CSID.
    pub fn request_id(&self) -> Option<&str> {
        self.request_id.as_deref()
    }

    /// Returns the `binarySecurityToken`, used as the basic-auth username. It holds the
    /// [certificate](Self::certificate).
    pub fn binary_security_token(&self) -> &str {
        &self.binary_security_token
    }

    /// Reads the certificate in the `binarySecurityToken`, to sign invoices with or to
    /// check its expiry, VAT number and permitted invoice types.
    ///
    /// Combine it with the private key of the CSR in
    /// [`InvoiceSigner::new`](crate::invoice::sign::InvoiceSigner::new), or pass it to
    /// [`begin_signing`](crate::invoice::FinalizedInvoice::begin_signing) when the key is
    /// in an HSM or KMS. Both reject a key that does not match.
    ///
    /// # Errors
    /// See [`Certificate::from_binary_security_token`].
    ///
    /// # Examples
    /// ```rust,no_run
    /// use fatoora_core::{Error, api::ProductionCsid, csr::SigningKey};
    /// use fatoora_core::invoice::sign::InvoiceSigner;
    ///
    /// fn signer(credentials: &ProductionCsid, key: SigningKey) -> Result<InvoiceSigner, Error> {
    ///     Ok(InvoiceSigner::new(credentials.certificate()?, key)?)
    /// }
    /// ```
    pub fn certificate(&self) -> Result<Certificate, CertificateError> {
        Certificate::from_binary_security_token(&self.binary_security_token)
    }

    /// Returns the API secret, used as the basic-auth password.
    pub fn secret(&self) -> &str {
        &self.secret
    }
}

/// Compliance CSID (CCSID) credentials, as returned by
/// [`ZatcaClient::request_compliance_csid`] and, for most renewals,
/// [`ZatcaClient::renew_csid`].
///
/// Used to run compliance checks and to request a production CSID.
pub type ComplianceCsid = CsidCredentials<Compliance>;

/// Production CSID (PCSID) credentials, as returned by
/// [`ZatcaClient::request_production_csid`].
///
/// Used to report and clear invoices.
pub type ProductionCsid = CsidCredentials<Production>;

/// What ZATCA returned for a renewal, from [`ZatcaClient::renew_csid`].
///
/// Keep the current production credentials until you have the new ones.
///
/// # Examples
/// ```rust
/// use fatoora_core::api::{ProductionCsid, RenewalOutcome, ZatcaClient, ZatcaError};
/// use fatoora_core::invoice::SignedInvoice;
///
/// async fn finish(
///     client: &ZatcaClient,
///     outcome: RenewalOutcome,
///     samples: &[SignedInvoice], // signed with the new certificate
/// ) -> Result<ProductionCsid, ZatcaError> {
///     let compliance = match outcome {
///         RenewalOutcome::Renewed(credentials) => return Ok(credentials),
///         RenewalOutcome::ComplianceRequired(credentials) => credentials,
///     };
///     for invoice in samples {
///         client.check_invoice_compliance(invoice, &compliance).await?.ensure_accepted()?;
///     }
///     client.request_production_csid(&compliance).await
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[must_use = "the renewal is not finished while compliance checks are required"]
pub enum RenewalOutcome {
    /// The new certificate must pass the compliance checks first: HTTP 428 with
    /// `NOT_COMPLIANT`. The credentials always have a request ID. Send sample invoices with these credentials, then exchange them through
    /// [`ZatcaClient::request_production_csid`]. They cannot report or clear
    /// invoices.
    ComplianceRequired(ComplianceCsid),
    /// The new production credentials, ready to use: HTTP 200 with `ISSUED`. The
    /// developer portal sandbox skips the compliance checks and returns these.
    Renewed(ProductionCsid),
}

/// Placeholder printed in place of credential material in `Debug` output.
pub(crate) const REDACTED: &str = "<redacted>";

/// Prints [`REDACTED`] without quotes.
struct Redacted;

impl std::fmt::Debug for Redacted {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(REDACTED)
    }
}

// Manual impl: a derived `Debug` would print the binary security token and secret.
impl<T> std::fmt::Debug for CsidCredentials<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CsidCredentials")
            .field("env", &self.env)
            .field("request_id", &self.request_id)
            .field("binary_security_token", &Redacted)
            .field("secret", &Redacted)
            .finish()
    }
}

// Public API
impl ZatcaClient {
    /// Create a new API client with the default settings of [`ZatcaClient::builder`].
    /// Takes an [`Environment`] or a [`Config`].
    ///
    /// # Errors
    /// Same as [`ZatcaClientBuilder::build`].
    pub fn new(config: impl Into<Config>) -> Result<Self, ZatcaError> {
        Self::builder(config).build()
    }

    /// Configure a client: its timeouts, response limit, endpoint and proxy.
    /// Takes an [`Environment`] or a [`Config`].
    ///
    /// Reuse one client for many requests. It keeps its connections open for the
    /// next request.
    pub fn builder(config: impl Into<Config>) -> ZatcaClientBuilder {
        ZatcaClientBuilder::new(config.into())
    }

    /// Create a new API client whose requests fail after `timeout`. Same as
    /// setting [`ZatcaClientBuilder::timeout`].
    ///
    /// The timeout covers each whole request, from connecting until the response
    /// body has been read. A request that times out before the response arrives
    /// fails with [`ZatcaError::NetworkError`], or [`ZatcaError::ConnectFailed`]
    /// if the time to connect ran out; one that times out while reading
    /// the body fails with [`ZatcaError::ResponseRead`].
    /// They classify as [`ErrorKind::Network`](crate::ErrorKind::Network).
    ///
    /// # Errors
    /// Same as [`ZatcaClientBuilder::build`]. A `timeout` of zero is
    /// [`ClientConfigProblem::InvalidTimeout`].
    ///
    /// # Examples
    /// ```rust,no_run
    /// use std::time::Duration;
    /// use fatoora_core::api::{ZatcaClient, ZatcaError};
    /// use fatoora_core::config::Environment;
    ///
    /// let client = ZatcaClient::with_timeout(Environment::NonProduction, Duration::from_secs(30))?;
    /// # let _ = client;
    /// # Ok::<(), ZatcaError>(())
    /// ```
    pub fn with_timeout(
        config: impl Into<Config>,
        timeout: std::time::Duration,
    ) -> Result<Self, ZatcaError> {
        Self::builder(config).timeout(timeout).build()
    }

    /// The limit for each whole request.
    pub fn timeout(&self) -> std::time::Duration {
        self.timeout
    }

    /// The limit for making a connection.
    pub fn connect_timeout(&self) -> std::time::Duration {
        self.connect_timeout
    }

    /// The largest response body the client reads.
    pub fn max_response_bytes(&self) -> usize {
        self.max_response_bytes
    }

    /// The address that requests are sent to, with a trailing slash.
    pub fn endpoint(&self) -> &str {
        &self.base_url
    }

    /// Report a simplified invoice to ZATCA's gateway.
    /// See [ZATCA documentation](https://sandbox.zatca.gov.sa/IntegrationSandbox/reporting-api) for more details.
    ///
    /// Prepare an owned request without sending it; decode through the returned request.
    ///
    /// `accept_language` is the language of ZATCA's messages: `en`, which is the default, or
    /// `ar`. A region, such as `ar-SA`, makes no difference.
    ///
    /// # Errors
    /// Returns [`ZatcaError`] for invalid credentials, invoice scope, or request data. Another
    /// language is [`ClientStateProblem::UnsupportedLanguage`].
    pub fn prepare_report_simplified_invoice(
        &self,
        invoice: &SignedInvoice,
        credentials: &CsidCredentials<Production>,
        accept_language: Option<&str>,
    ) -> Result<InvoiceRequest, ZatcaError> {
        self.ensure_env(credentials)?;
        if !invoice.data().invoice_type().is_simplified() {
            return Err(ZatcaError::ClientState(
                ClientStateProblem::InvoiceNotSimplified,
            ));
        }

        self.prepare_submission(
            InvoiceOperation::Reporting,
            invoice,
            credentials,
            accept_language,
        )
    }

    /// Clear a standard invoice through ZATCA's gateway.
    /// See [ZATCA documentation](https://sandbox.zatca.gov.sa/Integration/clearance-api) for more details.
    ///
    /// Prepare an owned request without sending it; decode through the returned request.
    ///
    /// Leave `accept_language` unset, or `en`: [`ZatcaError::ClearanceDisabled`] is only
    /// recognised in English.
    ///
    /// # Errors
    /// Returns [`ZatcaError`] for invalid credentials, invoice scope, or request data.
    pub fn prepare_clear_standard_invoice(
        &self,
        invoice: &SignedInvoice,
        credentials: &CsidCredentials<Production>,
        accept_language: Option<&str>,
    ) -> Result<InvoiceRequest, ZatcaError> {
        self.ensure_env(credentials)?;
        if invoice.data().invoice_type().is_simplified() {
            return Err(ZatcaError::ClientState(
                ClientStateProblem::InvoiceNotStandard,
            ));
        }

        self.prepare_submission(
            InvoiceOperation::Clearance,
            invoice,
            credentials,
            accept_language,
        )
    }

    /// Report a standard invoice, credit note or debit note while ZATCA has disabled
    /// clearance.
    ///
    /// Use it only after ZATCA answered the clearance of this invoice with
    /// [`ZatcaError::ClearanceDisabled`], and pass the same signed invoice. If the clearance
    /// ended with a timeout, a server error or a broken answer, do not use it: submit the
    /// invoice for clearance again. Another redirect does not allow a report either: keep the
    /// answer and ask ZATCA.
    ///
    /// Every clearance of this invoice counts, not only the last. If an earlier one got no
    /// answer, ZATCA may have cleared the invoice then, and a report would make it cleared and
    /// reported. Ask ZATCA what happened to it before you report.
    ///
    /// If the report itself gets no answer, ZATCA may have the invoice. Report the same signed
    /// invoice again. HTTP 409 is an error here and can mean that the invoice was reported the
    /// first time: read its message, and do not make a new invoice.
    ///
    /// The invoice is then reported, not cleared: the response has no cleared invoice, and
    /// ZATCA adds no stamp or QR code.
    ///
    /// Prepare an owned request without sending it; decode through the returned request.
    ///
    /// `accept_language` is the language of ZATCA's messages: `en`, which is the default, or
    /// `ar`. A region, such as `ar-SA`, makes no difference.
    ///
    /// # Errors
    /// Returns [`ZatcaError`] for invalid credentials, invoice scope, or request data. A
    /// simplified invoice is [`ClientStateProblem::InvoiceNotStandard`], and another language
    /// is [`ClientStateProblem::UnsupportedLanguage`].
    pub fn prepare_report_standard_invoice(
        &self,
        invoice: &SignedInvoice,
        credentials: &CsidCredentials<Production>,
        accept_language: Option<&str>,
    ) -> Result<InvoiceRequest, ZatcaError> {
        self.ensure_env(credentials)?;
        if invoice.data().invoice_type().is_simplified() {
            return Err(ZatcaError::ClientState(
                ClientStateProblem::InvoiceNotStandard,
            ));
        }
        self.prepare_submission(
            InvoiceOperation::StandardReporting,
            invoice,
            credentials,
            accept_language,
        )
    }

    /// Check invoice compliance through ZATCA's gateway.
    /// See [ZATCA documentation](https://sandbox.zatca.gov.sa/IntegrationSandbox/preInvoice-api) for more details.
    ///
    /// Prepare an owned request without sending it; decode through the returned request.
    ///
    /// # Errors
    /// Returns [`ZatcaError`] for invalid credentials, invoice scope, or request data.
    pub fn prepare_check_invoice_compliance(
        &self,
        invoice: &SignedInvoice,
        credentials: &CsidCredentials<Compliance>,
    ) -> Result<InvoiceRequest, ZatcaError> {
        self.ensure_env(credentials)?;
        let request = self
            .new_request("POST", InvoiceOperation::Compliance.path())
            .header("Accept", "application/json")
            .header("Accept-Language", "en")
            .header("Accept-Version", "V2")
            .header("Content-Type", "application/json")
            .basic_auth(
                credentials.binary_security_token().to_string(),
                Some(credentials.secret().to_string()),
            )
            .json_text(invoice.to_submission_json())
            .finish()?;
        Ok(InvoiceRequest::new(request, InvoiceOperation::Compliance))
    }
    /// Request a compliance CSID from ZATCA by submitting a CSR.
    /// See [ZATCA
    /// documentation](https://sandbox.zatca.gov.sa/IntegrationSandbox/complianceCert-api) for more details.
    ///
    /// Prepare an owned request without sending it; decode through the returned request.
    ///
    /// # Errors
    /// Returns [`ZatcaError`] if request data cannot be prepared.
    pub fn prepare_request_compliance_csid(
        &self,
        csr: &Csr,
        otp: &str,
    ) -> Result<ComplianceRequest, ZatcaError> {
        let encoded_csr = csr.to_pem_base64().map_err(not_built)?;
        let csr_payload = serde_json::json!({ "csr": encoded_csr });
        let request = self
            .new_request("POST", "compliance")
            .header("Accept", "application/json")
            .header("OTP", otp)
            .header("Accept-Version", "V2")
            .header("Content-Type", "application/json")
            .json(&csr_payload)
            .finish()?;
        Ok(ComplianceRequest::new(request, self.config.env()))
    }

    /// Requests a production CSID from ZATCA using a compliance CSID previously obtained e.g. from [request_compliance_csid][ZatcaClient::request_compliance_csid].
    /// See [ZATCA documentation](https://sandbox.zatca.gov.sa/Integration/request-api) for more details.
    ///
    /// Prepare an owned request without sending it; decode through the returned request.
    ///
    /// # Errors
    /// Returns [`ZatcaError`] if the request fails or the compliance CSID is missing data.
    pub fn prepare_request_production_csid(
        &self,
        ccsid: &CsidCredentials<Compliance>,
    ) -> Result<ProductionRequest, ZatcaError> {
        self.ensure_env(ccsid)?;
        let request_id = ccsid.request_id().ok_or(ZatcaError::ClientState(
            ClientStateProblem::MissingRequestId,
        ))?;
        let payload = serde_json::json!({
            "compliance_request_id": request_id,
        });

        let request = self
            .new_request("POST", "production/csids")
            .header("Accept", "application/json")
            .header("Accept-Version", "V2")
            .header("Content-Type", "application/json")
            .basic_auth(
                ccsid.binary_security_token().to_string(),
                Some(ccsid.secret().to_string()),
            )
            .json(&payload)
            .finish()?;
        Ok(ProductionRequest::new(request, self.config.env()))
    }

    /// Renew a production CSID by submitting a new CSR.
    /// See [ZATCA documentation](https://sandbox.zatca.gov.sa/Integration/renewal-api) for more details.
    ///
    /// Prepare an owned request without sending it; decode through the returned request.
    ///
    /// `accept_language` is the language of ZATCA's messages: `en`, which is the default, or
    /// `ar`. A region, such as `ar-SA`, makes no difference.
    ///
    /// # Errors
    /// Returns [`ZatcaError`] if request data cannot be prepared. Another language is
    /// [`ClientStateProblem::UnsupportedLanguage`].
    pub fn prepare_renew_csid(
        &self,
        pcsid: &CsidCredentials<Production>,
        csr: &Csr,
        otp: &str,
        accept_language: Option<&str>,
    ) -> Result<RenewalRequest, ZatcaError> {
        self.ensure_env(pcsid)?;
        let language = message_language(accept_language)?;
        let encoded_csr = csr.to_pem_base64().map_err(not_built)?;
        let csr_payload = serde_json::json!({ "csr": encoded_csr });
        let request = self
            .new_request("PATCH", "production/csids")
            .header("Accept", "application/json")
            .header("OTP", otp)
            .header("Accept-Version", "V2")
            .header("Content-Type", "application/json")
            .basic_auth(
                pcsid.binary_security_token().to_string(),
                Some(pcsid.secret().to_string()),
            )
            .json(&csr_payload)
            .header("accept-language", language)
            .finish()?;

        Ok(RenewalRequest::new(request, self.config.env()))
    }
}

/// The `accept-language` header for the language that the caller asked for. ZATCA documents
/// `en` and `ar`. A tag can have a region, such as `ar-SA`, which makes no difference here.
fn message_language(requested: Option<&str>) -> Result<&'static str, ZatcaError> {
    let Some(tag) = requested else {
        return Ok("en");
    };
    let mut subtags = tag.split('-');
    let language = subtags.next().unwrap_or_default();
    let is_tag = subtags.all(|subtag| {
        !subtag.is_empty() && subtag.bytes().all(|byte| byte.is_ascii_alphanumeric())
    });
    ["en", "ar"]
        .into_iter()
        .find(|known| is_tag && language.eq_ignore_ascii_case(known))
        .ok_or(ZatcaError::ClientState(
            ClientStateProblem::UnsupportedLanguage,
        ))
}

fn not_built(error: impl std::fmt::Display) -> ZatcaError {
    ZatcaError::Http(error.to_string())
}

/// Appends the parts of a response body to `body` until it is larger than `limit`, and
/// returns whether all of it fits. The size is checked before each part is kept, because a
/// server need not announce it.
#[cfg(not(target_arch = "wasm32"))]
async fn read_body(
    response: &mut reqwest::Response,
    limit: usize,
    body: &mut Vec<u8>,
) -> Result<bool, reqwest::Error> {
    if response
        .content_length()
        .is_some_and(|length| length > limit as u64)
    {
        return Ok(false);
    }
    while let Some(chunk) = response.chunk().await? {
        if chunk.len() > limit - body.len() {
            return Ok(false);
        }
        body.extend_from_slice(&chunk);
    }
    Ok(true)
}

/// The error with its causes, such as "connection refused", which reqwest leaves out.
#[cfg(not(target_arch = "wasm32"))]
fn with_causes(error: &dyn std::error::Error) -> String {
    let mut text = error.to_string();
    let mut cause = error.source();
    while let Some(error) = cause {
        let part = error.to_string();
        if !text.ends_with(&part) {
            text = format!("{text}: {part}");
        }
        cause = error.source();
    }
    text
}

#[cfg(not(target_arch = "wasm32"))]
impl ZatcaClient {
    /// Sends a prepared request once and returns the response as it arrived, to
    /// [store](HttpResponse) before you decode it with `decode_response` of the request.
    ///
    /// `request` is a prepared request, such as an [`InvoiceRequest`], or its
    /// [`HttpRequest`]. Any HTTP status is a response here, also 401 or 500, and also when the body broke
    /// off. [`report_simplified_invoice`](Self::report_simplified_invoice) and the other
    /// calls do the same in one step, and only give you the decoded result.
    ///
    /// # Errors
    /// - [`ZatcaError::ClientState`] if the request was prepared by a client with another
    ///   endpoint.
    /// - [`ZatcaError::Http`] if the request cannot be built.
    /// - [`ZatcaError::ConnectFailed`] if no connection was made. Nothing was sent.
    /// - [`ZatcaError::NetworkError`] if no response arrived. ZATCA may have received the
    ///   request.
    /// - [`ZatcaError::CredentialsResponseLost`] instead, if the request has an OTP.
    pub async fn send(
        &self,
        request: &impl AsRef<HttpRequest>,
    ) -> Result<HttpResponse, ZatcaError> {
        let request = request.as_ref();
        self.ensure_endpoint(request.endpoint())?;
        let method = reqwest::Method::from_bytes(request.method().as_bytes()).map_err(not_built)?;
        let mut builder = self._client.request(method, request.url());
        for (name, value) in request.headers() {
            builder = builder.header(name, value);
        }
        let mut response = builder
            .body(request.body().to_vec())
            .send()
            .await
            .map_err(|e| {
                let text = with_causes(&e);
                if e.is_builder() {
                    ZatcaError::Http(text)
                } else if e.is_connect() {
                    // Only the connector fails this way, before the request is written.
                    ZatcaError::ConnectFailed(text)
                } else if request.has_otp() {
                    ZatcaError::NetworkError(text).of_otp_request()
                } else {
                    ZatcaError::NetworkError(text)
                }
            })?;
        let headers: Vec<_> = response
            .headers()
            .iter()
            .map(|(name, value)| {
                let value = value.as_bytes().iter().copied().map(char::from);
                (name.as_str().to_owned(), value.collect())
            })
            .collect();
        let status = response.status().as_u16();
        let limit = self.max_response_bytes;
        let mut body = Vec::new();
        let read = read_body(&mut response, limit, &mut body).await;
        let received = HttpResponse::new(status, headers, body);
        Ok(match read {
            Ok(true) => received,
            Ok(false) => received.too_large(limit),
            Err(error) => received.interrupted(with_causes(&error)),
        })
    }
}

impl ZatcaClient {
    #[cfg(not(target_arch = "wasm32"))]
    /// Prepare, send through the native HTTP client, and decode the response.
    ///
    /// A decoded 2xx response is returned even if ZATCA did not accept the
    /// invoice; check [`ValidationResponse::outcome`] or call
    /// [`ValidationResponse::ensure_accepted`].
    ///
    /// `accept_language` is the language of ZATCA's messages: `en`, which is the default, or
    /// `ar`. A region, such as `ar-SA`, makes no difference.
    ///
    /// # Errors
    /// - [`ZatcaError::ClientState`] if the credentials' environment differs from
    ///   the client's, the invoice type does not match the endpoint, or
    ///   `accept_language` is neither `en` nor `ar`.
    /// - [`ZatcaError::Http`] if the request cannot be built.
    /// - [`ZatcaError::ConnectFailed`] if no connection is made.
    /// - [`ZatcaError::NetworkError`] if no response arrives.
    /// - [`ZatcaError::ResponseRead`] if the body of a 2xx, 400 or 409 response is lost.
    /// - [`ZatcaError::ResponseTooLarge`] if it is larger than the limit.
    /// - [`ZatcaError::Response`] for a non-2xx HTTP status.
    /// - [`ZatcaError::ResponseEncoding`] or [`ZatcaError::ResponseDecode`] if a 2xx body
    ///   is not a valid validation response.
    pub async fn report_simplified_invoice(
        &self,
        invoice: &SignedInvoice,
        credentials: &CsidCredentials<Production>,
        accept_language: Option<&str>,
    ) -> Result<ValidationResponse, ZatcaError> {
        let prepared =
            self.prepare_report_simplified_invoice(invoice, credentials, accept_language)?;
        let response = self.send(&prepared).await?;
        prepared.decode_response(&response)
    }

    #[cfg(not(target_arch = "wasm32"))]
    /// Prepare, send through the native HTTP client, and decode the response.
    ///
    /// A decoded 2xx response is returned even if ZATCA did not accept the
    /// invoice; check [`ValidationResponse::outcome`] or call
    /// [`ValidationResponse::ensure_accepted`].
    ///
    /// # Errors
    /// - [`ZatcaError::ClientState`] if the credentials' environment differs from
    ///   the client's, the invoice type does not match the endpoint, or
    ///   `accept_language` is neither `en` nor `ar`.
    /// - [`ZatcaError::Http`] if the request cannot be built.
    /// - [`ZatcaError::ConnectFailed`] if no connection is made.
    /// - [`ZatcaError::NetworkError`] if no response arrives.
    /// - [`ZatcaError::ClearanceDisabled`] if ZATCA says that clearance is disabled. Send the
    ///   same invoice with [`report_standard_invoice`](Self::report_standard_invoice). Only the
    ///   English message is recognised, so leave `accept_language` unset, or `en`.
    /// - [`ZatcaError::ResponseRead`] if the body of a 2xx, 303, 400 or 409 response is lost.
    /// - [`ZatcaError::ResponseTooLarge`] if it is larger than the limit.
    /// - [`ZatcaError::Response`] for any other non-2xx HTTP status.
    /// - [`ZatcaError::ResponseEncoding`] or [`ZatcaError::ResponseDecode`] if a 2xx body
    ///   is not a valid validation response.
    pub async fn clear_standard_invoice(
        &self,
        invoice: &SignedInvoice,
        credentials: &CsidCredentials<Production>,
        accept_language: Option<&str>,
    ) -> Result<ValidationResponse, ZatcaError> {
        let prepared =
            self.prepare_clear_standard_invoice(invoice, credentials, accept_language)?;
        let response = self.send(&prepared).await?;
        prepared.decode_response(&response)
    }

    #[cfg(not(target_arch = "wasm32"))]
    /// Prepare, send through the native HTTP client, and decode the response.
    ///
    /// Report a standard invoice, credit note or debit note while ZATCA has disabled clearance.
    /// See [`prepare_report_standard_invoice`](Self::prepare_report_standard_invoice) for when
    /// to use it.
    ///
    /// A decoded 2xx response is returned even if ZATCA did not accept the
    /// invoice; check [`ValidationResponse::outcome`] or call
    /// [`ValidationResponse::ensure_accepted`].
    ///
    /// `accept_language` is the language of ZATCA's messages: `en`, which is the default, or
    /// `ar`. A region, such as `ar-SA`, makes no difference.
    ///
    /// # Errors
    /// - [`ZatcaError::ClientState`] if the credentials' environment differs from
    ///   the client's, the invoice is not a standard one, or `accept_language` is
    ///   neither `en` nor `ar`.
    /// - [`ZatcaError::Http`] if the request cannot be built.
    /// - [`ZatcaError::ConnectFailed`] if no connection is made.
    /// - [`ZatcaError::NetworkError`] if no response arrives.
    /// - [`ZatcaError::ResponseRead`] if the body of a 2xx, 400 or 409 response is lost.
    /// - [`ZatcaError::ResponseTooLarge`] if it is larger than the limit.
    /// - [`ZatcaError::Response`] for a non-2xx HTTP status. That includes HTTP 409, which ZATCA
    ///   describes as a duplicate only for simplified invoices. The invoice may already be
    ///   reported, so read the message.
    /// - [`ZatcaError::ResponseEncoding`] or [`ZatcaError::ResponseDecode`] if a 2xx body
    ///   is not a valid validation response.
    ///
    /// # Examples
    /// The example is for the first clearance of an invoice. It reports as soon as ZATCA says
    /// that clearance is disabled, which is only right if no earlier clearance of the same
    /// invoice is without an answer.
    /// ```rust
    /// use fatoora_core::api::{ProductionCsid, ValidationResponse, ZatcaClient, ZatcaError};
    /// use fatoora_core::invoice::SignedInvoice;
    ///
    /// /// Call it for an invoice that was not sent before.
    /// async fn submit(
    ///     client: &ZatcaClient,
    ///     invoice: &SignedInvoice,
    ///     credentials: &ProductionCsid,
    /// ) -> Result<ValidationResponse, ZatcaError> {
    ///     match client.clear_standard_invoice(invoice, credentials, None).await {
    ///         Err(ZatcaError::ClearanceDisabled(_)) => {
    ///             client.report_standard_invoice(invoice, credentials, None).await
    ///         }
    ///         result => result,
    ///     }
    /// }
    /// ```
    pub async fn report_standard_invoice(
        &self,
        invoice: &SignedInvoice,
        credentials: &CsidCredentials<Production>,
        accept_language: Option<&str>,
    ) -> Result<ValidationResponse, ZatcaError> {
        let prepared =
            self.prepare_report_standard_invoice(invoice, credentials, accept_language)?;
        let response = self.send(&prepared).await?;
        prepared.decode_response(&response)
    }

    #[cfg(not(target_arch = "wasm32"))]
    /// Prepare, send through the native HTTP client, and decode the response.
    ///
    /// A decoded 2xx response is returned even if ZATCA did not accept the
    /// invoice; check [`ValidationResponse::outcome`] or call
    /// [`ValidationResponse::ensure_accepted`].
    ///
    /// # Errors
    /// - [`ZatcaError::ClientState`] if the credentials' environment differs from
    ///   the client's, or (reporting/clearance only) the invoice type does not
    ///   match the endpoint.
    /// - [`ZatcaError::Http`] if the request cannot be built.
    /// - [`ZatcaError::ConnectFailed`] if no connection is made.
    /// - [`ZatcaError::NetworkError`] if no response arrives.
    /// - [`ZatcaError::ResponseRead`] if the body of a 2xx, 400 or 409 response is lost.
    /// - [`ZatcaError::ResponseTooLarge`] if it is larger than the limit.
    /// - [`ZatcaError::Response`] for a non-2xx HTTP status.
    /// - [`ZatcaError::ResponseEncoding`] or [`ZatcaError::ResponseDecode`] if a 2xx body
    ///   is not a valid validation response.
    pub async fn check_invoice_compliance(
        &self,
        invoice: &SignedInvoice,
        credentials: &CsidCredentials<Compliance>,
    ) -> Result<ValidationResponse, ZatcaError> {
        let prepared = self.prepare_check_invoice_compliance(invoice, credentials)?;
        let response = self.send(&prepared).await?;
        prepared.decode_response(&response)
    }

    #[cfg(not(target_arch = "wasm32"))]
    /// Prepare, send through the native HTTP client, and decode the response.
    ///
    /// # Errors
    /// - [`ZatcaError::Http`] if the request cannot be built.
    /// - [`ZatcaError::ConnectFailed`] if no connection is made.
    /// - [`ZatcaError::CredentialsResponseLost`] if no response arrives, or the body of a 2xx
    ///   response is lost or larger than the limit. The OTP cannot be used again.
    /// - [`ZatcaError::Unauthorized`] for HTTP 401 and [`ZatcaError::ServerError`]
    ///   for HTTP 5xx.
    /// - [`ZatcaError::Response`] for any other status that is not 2xx.
    /// - [`ZatcaError::ResponseEncoding`] or [`ZatcaError::ResponseDecode`] if it has no
    ///   usable credentials.
    pub async fn request_compliance_csid(
        &self,
        csr: &Csr,
        otp: &str,
    ) -> Result<CsidCredentials<Compliance>, ZatcaError> {
        let prepared = self.prepare_request_compliance_csid(csr, otp)?;
        let response = self.send(&prepared).await?;
        prepared.decode_response(&response)
    }

    #[cfg(not(target_arch = "wasm32"))]
    /// Prepare, send through the native HTTP client, and decode the response.
    ///
    /// # Errors
    /// - [`ZatcaError::ClientState`] if the credentials' environment differs from
    ///   the client's or they have no compliance request ID.
    /// - [`ZatcaError::Http`] if the request cannot be built.
    /// - [`ZatcaError::ConnectFailed`] if no connection is made.
    /// - [`ZatcaError::NetworkError`] if no response arrives.
    /// - [`ZatcaError::Unauthorized`] for HTTP 401 and [`ZatcaError::ServerError`]
    ///   for HTTP 5xx.
    /// - [`ZatcaError::Response`] for any other status that is not 2xx.
    /// - [`ZatcaError::ResponseRead`] if the body of a 2xx response is lost.
    /// - [`ZatcaError::ResponseTooLarge`] if it is larger than the limit.
    /// - [`ZatcaError::ResponseEncoding`] or [`ZatcaError::ResponseDecode`] if it has no
    ///   usable credentials.
    pub async fn request_production_csid(
        &self,
        ccsid: &CsidCredentials<Compliance>,
    ) -> Result<CsidCredentials<Production>, ZatcaError> {
        let prepared = self.prepare_request_production_csid(ccsid)?;
        let response = self.send(&prepared).await?;
        prepared.decode_response(&response)
    }

    #[cfg(not(target_arch = "wasm32"))]
    /// Prepare, send through the native HTTP client, and decode the response.
    ///
    /// ZATCA normally answers with compliance credentials, so the renewal is not
    /// finished yet: see [`RenewalOutcome`]. Until 0.8 this returned them as
    /// production credentials.
    ///
    /// `accept_language` is the language of ZATCA's messages: `en`, which is the default, or
    /// `ar`. A region, such as `ar-SA`, makes no difference.
    ///
    /// # Errors
    /// - [`ZatcaError::ClientState`] if the credentials' environment differs from
    ///   the client's, or `accept_language` is neither `en` nor `ar`.
    /// - [`ZatcaError::Http`] if the request cannot be built.
    /// - [`ZatcaError::ConnectFailed`] if no connection is made.
    /// - [`ZatcaError::CredentialsResponseLost`] if no response arrives, or the body of a 2xx
    ///   or 428 response is lost or larger than the limit. The OTP cannot be used again, and
    ///   the old credentials may be revoked.
    /// - [`ZatcaError::Unauthorized`] for HTTP 401 and [`ZatcaError::ServerError`]
    ///   for HTTP 5xx.
    /// - [`ZatcaError::RenewalResponse`] if a 2xx or 428 response does not
    ///   establish which credentials it has.
    /// - [`ZatcaError::ResponseEncoding`] if it is not text.
    /// - [`ZatcaError::Response`] for any other status.
    pub async fn renew_csid(
        &self,
        pcsid: &CsidCredentials<Production>,
        csr: &Csr,
        otp: &str,
        accept_language: Option<&str>,
    ) -> Result<RenewalOutcome, ZatcaError> {
        let prepared = self.prepare_renew_csid(pcsid, csr, otp, accept_language)?;
        let response = self.send(&prepared).await?;
        prepared.decode_response(&response)
    }
}

// Private API
impl ZatcaClient {
    fn build_endpoint(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path.trim_start_matches('/'))
    }

    /// Reporting and clearance differ in the endpoint and in how the response is read. The
    /// caller has checked the credentials and the type of invoice.
    fn prepare_submission(
        &self,
        operation: InvoiceOperation,
        invoice: &SignedInvoice,
        credentials: &CsidCredentials<Production>,
        accept_language: Option<&str>,
    ) -> Result<InvoiceRequest, ZatcaError> {
        let language = message_language(accept_language)?;
        let request = self
            .new_request("POST", operation.path())
            .header("Accept", "application/json")
            .header("Accept-Version", "V2")
            .header("Content-Type", "application/json")
            .header("Clearance-Status", self.clearance_status(operation))
            .basic_auth(
                credentials.binary_security_token().to_string(),
                Some(credentials.secret().to_string()),
            )
            .json_text(invoice.to_submission_json())
            .header("accept-language", language)
            .finish()?;
        Ok(InvoiceRequest::new(request, operation))
    }

    /// The `Clearance-Status` header: "1" asks for clearance, and every report says "0". The
    /// reasons are in `docs/development/clearance-disabled-evidence.md`.
    fn clearance_status(&self, operation: InvoiceOperation) -> &'static str {
        if operation == InvoiceOperation::Clearance && !self.sandbox_clearance_disabled {
            "1"
        } else {
            "0"
        }
    }

    fn new_request(&self, method: &'static str, path: &str) -> HttpRequest {
        HttpRequest::new(method, self.build_endpoint(path), self.base_url.clone())
    }

    /// Refuses a request that a client with another [endpoint](HttpRequest::endpoint)
    /// prepared, before it goes there with this client's settings. The address of the
    /// request does not tell, because one endpoint can be a folder of another. Public for
    /// the bindings that send it themselves.
    #[doc(hidden)]
    pub fn ensure_endpoint(&self, endpoint: &str) -> Result<(), ZatcaError> {
        if endpoint == self.base_url {
            return Ok(());
        }
        Err(ZatcaError::ClientState(
            ClientStateProblem::EndpointMismatch,
        ))
    }

    fn ensure_env<T>(&self, creds: &CsidCredentials<T>) -> Result<(), ZatcaError> {
        if creds.env() != self.config.env() {
            return Err(ZatcaError::ClientState(
                ClientStateProblem::EnvironmentMismatch,
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        csr::CsrProperties,
        invoice::{
            Address, CountryCode, InvoiceBuilder, InvoiceSubType, InvoiceType, LineItem, Party,
            SellerRole, VatCategory,
        },
    };
    use httpmock::{Method::PATCH, Method::POST, MockServer};
    use std::path::Path;

    const TEST_TOKEN: &str = "TUlJQ1BUQ0NBZU9nQXdJQkFnSTOKEN";
    const TEST_SECRET: &str = "Dehvg1fc8GF6Jwt5bOxXwC6enSECRET";

    fn assert_redacted(rendered: &str) {
        assert!(!rendered.contains(TEST_TOKEN), "token leaked: {rendered}");
        assert!(!rendered.contains(TEST_SECRET), "secret leaked: {rendered}");
        assert!(
            rendered.contains("<redacted>"),
            "missing marker: {rendered}"
        );
    }

    #[test]
    fn csid_credentials_debug_redacts_token_and_secret() {
        let compliance = CsidCredentials::<Compliance>::new(
            Environment::Simulation,
            Some("1234567890123".into()),
            TEST_TOKEN,
            TEST_SECRET,
        );
        let production = CsidCredentials::<Production>::new(
            Environment::Production,
            None,
            TEST_TOKEN,
            TEST_SECRET,
        );
        for rendered in [
            format!("{compliance:?}"),
            format!("{compliance:#?}"),
            format!("{production:?}"),
            format!("{production:#?}"),
        ] {
            assert_redacted(&rendered);
            assert!(rendered.contains("CsidCredentials"));
        }
        let rendered = format!("{compliance:?}");
        assert!(rendered.contains("Simulation"));
        assert!(rendered.contains("1234567890123"));
        // Accessors still expose the real values.
        assert_eq!(compliance.binary_security_token(), TEST_TOKEN);
        assert_eq!(compliance.secret(), TEST_SECRET);
    }

    #[test]
    fn zatca_client_debug_contains_no_credentials() {
        let client = ZatcaClient::new(Config::default()).unwrap();
        for rendered in [format!("{client:?}"), format!("{client:#?}")] {
            assert!(!rendered.contains("Authorization"));
            assert!(!rendered.contains("secret"));
        }
    }

    #[test]
    fn deserialize_validation_response_with_info_object() {
        let payload = r#"{
          "validationResults": {
            "infoMessages": {
              "type": "INFO",
              "code": "XSD_ZATCA_VALID",
              "category": "XSD validation",
              "message": "Complied with UBL 2.1 standards in line with ZATCA specifications",
              "status": "PASS"
            }
          },
          "warningMessages": [],
          "errorMessages": [],
          "status": "PASS",
          "reportingStatus": "REPORTED",
          "clearanceStatus": null,
          "qrSellertStatus": null,
          "qrBuyertStatus": null
        }"#;

        let parsed: ValidationResponse = serde_json::from_str(payload).expect("deserialize");
        let info = parsed.validation_results().info_messages();
        assert_eq!(info.len(), 1);
        assert_eq!(info[0].code(), Some("XSD_ZATCA_VALID"));
    }

    #[test]
    fn deserialize_validation_response_with_info_array() {
        let payload = r#"{
          "validationResults": {
            "infoMessages": [
              {
                "type": "INFO",
                "code": "XSD_ZATCA_VALID",
                "category": "XSD validation",
                "message": "Complied with UBL 2.1 standards in line with ZATCA specifications",
                "status": "PASS"
              }
            ],
            "warningMessages": [],
            "errorMessages": [
              {
                "type": "ERROR",
                "code": "BR-KSA-37",
                "category": "KSA",
                "message": "The seller address building number must contain 4 digits.",
                "status": "ERROR"
              }
            ],
            "status": "ERROR"
          },
          "reportingStatus": "NOT_REPORTED",
          "clearanceStatus": null,
          "qrSellertStatus": null,
          "qrBuyertStatus": null
        }"#;

        let parsed: ValidationResponse = serde_json::from_str(payload).expect("deserialize");
        assert_eq!(parsed.validation_results().info_messages().len(), 1);
        assert_eq!(parsed.validation_results.error_messages.len(), 1);
    }

    #[test]
    fn deserialize_validation_response_defaults_info_messages() {
        let payload = r#"{
          "validationResults": {
            "warningMessages": [],
            "errorMessages": [],
            "status": "PASS"
          },
          "reportingStatus": "REPORTED",
          "clearanceStatus": null,
          "qrSellertStatus": null,
          "qrBuyertStatus": null
        }"#;

        let parsed: ValidationResponse = serde_json::from_str(payload).expect("deserialize");
        assert!(parsed.validation_results().info_messages().is_empty());
    }

    #[test]
    fn csid_credentials_new_stores_env() {
        let creds = CsidCredentials::<Compliance>::new(
            Environment::Simulation,
            Some("10".into()),
            "token",
            "secret",
        );
        assert_eq!(creds.env(), Environment::Simulation);
        assert_eq!(creds.request_id(), Some("10"));
    }

    #[test]
    fn response_getters_expose_fields() {
        let payload = r#"{
          "validationResults": {
            "infoMessages": {
              "type": "INFO",
              "code": "INFO_CODE",
              "category": "Info",
              "message": "ok",
              "status": "PASS"
            },
            "warningMessages": [
              {
                "type": "WARN",
                "code": "WARN_CODE",
                "category": "Warn",
                "message": "warn",
                "status": "WARN"
              }
            ],
            "errorMessages": [],
            "status": "PASS"
          },
          "reportingStatus": "REPORTED",
          "clearanceStatus": "CLEARED",
          "qrSellertStatus": "OK",
          "qrBuyertStatus": "OK"
        }"#;

        let parsed: ValidationResponse = serde_json::from_str(payload).expect("deserialize");
        assert_eq!(parsed.reporting_status(), Some(&ReportingStatus::Reported));
        assert_eq!(parsed.clearance_status(), Some(&ClearanceStatus::Cleared));
        assert_eq!(parsed.qr_seller_status(), Some("OK"));
        assert_eq!(parsed.qr_buyer_status(), Some("OK"));

        let results = parsed.validation_results();
        assert_eq!(results.status(), Some(&ValidationStatus::Pass));
        assert_eq!(results.warning_messages().len(), 1);
        let warning = &results.warning_messages()[0];
        assert_eq!(
            warning.message_type(),
            Some(&MessageType::Other("WARN".into()))
        );
        assert_eq!(warning.status().map(ValidationStatus::as_str), Some("WARN"));
        assert_eq!(results.error_messages().len(), 0);

        assert_eq!(results.info_messages().len(), 1);
        let message = &results.info_messages()[0];
        assert_eq!(message.message_type(), Some(&MessageType::Info));
        assert_eq!(message.code(), Some("INFO_CODE"));
        assert_eq!(message.category(), Some("Info"));
        assert_eq!(message.message(), Some("ok"));
        assert_eq!(message.status(), Some(&ValidationStatus::Pass));
    }

    #[test]
    fn error_response_getters_expose_fields() {
        let unauthorized = UnauthorizedResponse {
            timestamp: Some(1),
            status: Some(401),
            error: Some("Unauthorized".into()),
            message: Some("nope".into()),
        };
        assert_eq!(unauthorized.timestamp(), Some(1));
        assert_eq!(unauthorized.status(), Some(401));
        assert_eq!(unauthorized.error(), Some("Unauthorized"));
        assert_eq!(unauthorized.message(), Some("nope"));

        let server_error = ServerErrorResponse {
            http_status: Some(500),
            retry_after: None,
            had_otp: false,
            category: Some("Server".into()),
            code: Some("ERR".into()),
            message: Some("boom".into()),
        };
        assert_eq!(server_error.category(), Some("Server"));
        assert_eq!(server_error.code(), Some("ERR"));
        assert_eq!(server_error.message(), Some("boom"));
    }

    #[test]
    fn build_endpoint_trims_leading_slash() {
        let client = ZatcaClient::new(Config::default()).expect("client");
        let with_slash = client.build_endpoint("/invoices/reporting/single");
        let without_slash = client.build_endpoint("invoices/reporting/single");
        assert_eq!(with_slash, without_slash);
    }

    #[test]
    fn ensure_env_rejects_mismatch() {
        let client = ZatcaClient::new(Config::default()).expect("client");
        let creds =
            CsidCredentials::<Compliance>::new(Environment::Production, None, "token", "secret");
        let err = client.ensure_env(&creds).expect_err("env mismatch");
        assert!(matches!(err, ZatcaError::ClientState(_)));
    }

    #[tokio::test]
    async fn report_rejects_standard_invoice() {
        let signed_invoice = build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Standard));

        let creds = CsidCredentials::new(Environment::NonProduction, None, "token", "secret");
        let client = ZatcaClient::new(Config::default()).expect("client");

        let result = client
            .report_simplified_invoice(&signed_invoice, &creds, None)
            .await;
        assert!(matches!(
            result,
            Err(ZatcaError::ClientState(
                ClientStateProblem::InvoiceNotSimplified
            ))
        ));
    }

    #[tokio::test]
    async fn clearance_rejects_simplified_invoice() {
        let signed_invoice = build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Simplified));

        let creds = CsidCredentials::new(Environment::NonProduction, None, "token", "secret");
        let client = ZatcaClient::new(Config::default()).expect("client");

        let result = client
            .clear_standard_invoice(&signed_invoice, &creds, None)
            .await;
        assert!(matches!(
            result,
            Err(ZatcaError::ClientState(
                ClientStateProblem::InvoiceNotStandard
            ))
        ));
    }

    #[tokio::test]
    async fn compliance_rejects_env_mismatch() {
        let signed_invoice = build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Simplified));
        let client = ZatcaClient::new(Config::default()).expect("client");
        let creds = CsidCredentials::new(Environment::Production, None, "token", "secret");

        let result = client
            .check_invoice_compliance(&signed_invoice, &creds)
            .await;
        assert!(matches!(
            result,
            Err(ZatcaError::ClientState(
                ClientStateProblem::EnvironmentMismatch
            ))
        ));
    }

    #[tokio::test]
    async fn post_ccsid_requires_request_id() {
        let client = ZatcaClient::new(Config::default()).expect("client");
        let creds = CsidCredentials::new(Environment::NonProduction, None, "token", "secret");

        let result = client.request_production_csid(&creds).await;
        assert!(matches!(
            result,
            Err(ZatcaError::ClientState(
                ClientStateProblem::MissingRequestId
            ))
        ));
    }

    fn local_client(endpoint: String) -> ZatcaClient {
        ZatcaClient::builder(Environment::NonProduction)
            .endpoint(endpoint)
            .build()
            .expect("client")
    }

    #[test]
    fn with_timeout_rejects_zero() {
        let err =
            ZatcaClient::with_timeout(Config::default(), std::time::Duration::ZERO).unwrap_err();
        assert!(
            matches!(
                err,
                ZatcaError::ClientConfig(ClientConfigProblem::InvalidTimeout)
            ),
            "{err:?}"
        );
        assert_eq!(err.kind(), crate::ErrorKind::InvalidInput);
        assert!(err.to_string().contains("greater than zero"), "{err}");
        assert!(
            ZatcaClient::with_timeout(Config::default(), std::time::Duration::from_secs(5)).is_ok()
        );
    }

    #[test]
    fn with_timeout_fails_stalled_requests_as_network_errors() {
        use std::io::Read;
        // Accepts the connection and reads the request but never answers.
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let (done_tx, done_rx) = std::sync::mpsc::channel::<()>();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(std::time::Duration::from_millis(50)))
                .unwrap();
            let mut buffer = [0u8; 4096];
            while done_rx.try_recv().is_err() {
                let _ = stream.read(&mut buffer);
            }
        });
        let endpoint = format!("http://{address}/");

        let rt = tokio::runtime::Runtime::new().expect("runtime");
        let started = std::time::Instant::now();
        let err = rt.block_on(async {
            let client = ZatcaClient::builder(Environment::NonProduction)
                .endpoint(endpoint)
                .timeout(std::time::Duration::from_millis(200))
                .build()
                .expect("client");
            client
                .request_compliance_csid(&build_csr(), "123456")
                .await
                .unwrap_err()
        });
        done_tx.send(()).unwrap();
        server.join().unwrap();

        // The request has an OTP, so the same one cannot be sent again.
        let lost = matches!(
            err,
            ZatcaError::CredentialsResponseLost {
                http_status: None,
                ..
            }
        );
        assert!(lost, "{err:?}");
        assert!(!err.is_transient() && !err.should_resend_to_confirm() && !err.is_unsent());
        assert_eq!(err.kind(), crate::ErrorKind::Network);
        assert!(
            started.elapsed() < std::time::Duration::from_secs(10),
            "timeout was not applied"
        );
    }

    #[test]
    fn interrupted_renewal_body_loses_the_credentials() {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            for status in [200, 428] {
                let (mut stream, _) = listener.accept().unwrap();
                let mut request = [0; 8192];
                let _ = stream.read(&mut request).unwrap();
                write!(
                    stream,
                    "HTTP/1.1 {status} Test\r\nContent-Length: 500\r\nConnection: close\r\n\r\n{{\"secret\":\"{TEST_SECRET}\""
                )
                .unwrap();
            }
        });
        let endpoint = format!("http://{address}/");
        let rt = tokio::runtime::Runtime::new().expect("runtime");
        rt.block_on(async {
            let client = local_client(endpoint);
            let current =
                ProductionCsid::new(Environment::NonProduction, None, TEST_TOKEN, TEST_SECRET);
            for status in [200, 428] {
                let err = client
                    .renew_csid(&current, &build_csr(), "123456", None)
                    .await
                    .unwrap_err();
                let lost = matches!(err, ZatcaError::CredentialsResponseLost { .. });
                assert!(lost, "{err:?}");
                assert_eq!(err.http_status(), Some(status));
                assert!(!err.is_transient() && !err.should_resend_to_confirm());
                assert!(!format!("{err} {err:?}").contains(TEST_SECRET));
            }
        });
        server.join().unwrap();
    }

    #[test]
    fn renewal_credentials_stay_in_their_environment() {
        let client = |env| ZatcaClient::new(Config::new(env)).expect("client");
        let simulation = client(Environment::Simulation);
        let sandbox = client(Environment::NonProduction);
        let current = ProductionCsid::new(Environment::Simulation, None, "token", "secret");
        let csr = build_csr();
        let mismatch = |result: Result<(), ZatcaError>| {
            assert!(matches!(result, Err(ZatcaError::ClientState(_))));
        };
        mismatch(
            sandbox
                .prepare_renew_csid(&current, &csr, "123456", None)
                .map(drop),
        );

        let body = br#"{"requestID":88,"dispositionMessage":"NOT_COMPLIANT","binarySecurityToken":"new","secret":"key"}"#;
        let outcome = simulation
            .prepare_renew_csid(&current, &csr, "123456", None)
            .unwrap()
            .decode_response(&HttpResponse::new(428, [], body))
            .unwrap();
        let provisional =
            ComplianceCsid::new(Environment::Simulation, Some("88".into()), "new", "key");
        assert_eq!(
            outcome,
            RenewalOutcome::ComplianceRequired(provisional.clone())
        );
        let invoice = build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Simplified));
        mismatch(
            sandbox
                .prepare_check_invoice_compliance(&invoice, &provisional)
                .map(drop),
        );
        mismatch(
            sandbox
                .prepare_request_production_csid(&provisional)
                .map(drop),
        );
        // In their own environment they work for both.
        assert!(
            simulation
                .prepare_check_invoice_compliance(&invoice, &provisional)
                .is_ok()
        );
        assert!(
            simulation
                .prepare_request_production_csid(&provisional)
                .is_ok()
        );
    }

    fn try_start_server() -> Option<MockServer> {
        std::panic::catch_unwind(MockServer::start).ok()
    }

    #[test]
    fn zatca_invoice_endpoints_use_base_url() {
        let server = match try_start_server() {
            Some(server) => server,
            None => return,
        };
        let endpoint = server.base_url();
        let body = r#"{
          "validationResults": {
            "infoMessages": [],
            "warningMessages": [],
            "errorMessages": [],
            "status": "PASS"
          },
          "reportingStatus": "REPORTED",
          "clearanceStatus": null,
          "qrSellertStatus": null,
          "qrBuyertStatus": null
        }"#;

        let report_mock = server.mock(|when, then| {
            when.method(POST)
                .path("/invoices/reporting/single")
                .header("accept-language", "ar");
            then.status(200)
                .header("content-type", "application/json")
                .body(body);
        });

        let clear_mock = server.mock(|when, then| {
            when.method(POST)
                .path("/invoices/clearance/single")
                .header("accept-language", "en");
            then.status(200)
                .header("content-type", "application/json")
                .body(body);
        });

        let compliance_mock = server.mock(|when, then| {
            when.method(POST)
                .path("/compliance/invoices")
                .header("accept-language", "en");
            then.status(200)
                .header("content-type", "application/json")
                .body(body);
        });

        let rt = tokio::runtime::Runtime::new().expect("runtime");
        rt.block_on(async {
            let client = local_client(endpoint);
            let simplified = build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Simplified));
            let standard = build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Standard));
            let pcsid = CsidCredentials::new(Environment::NonProduction, None, "token", "secret");
            let ccsid = CsidCredentials::new(Environment::NonProduction, None, "token", "secret");

            let report = client
                .report_simplified_invoice(&simplified, &pcsid, Some("ar"))
                .await;
            assert!(report.is_ok());
            let clear = client.clear_standard_invoice(&standard, &pcsid, None).await;
            assert!(clear.is_ok());
            let compliance = client.check_invoice_compliance(&simplified, &ccsid).await;
            assert!(compliance.is_ok());

            report_mock.assert();
            clear_mock.assert();
            compliance_mock.assert();
        });
    }

    #[test]
    fn zatca_csid_endpoints_use_base_url() {
        let server = match try_start_server() {
            Some(server) => server,
            None => return,
        };
        let endpoint = server.base_url();
        let ccsid_body = r#"{
          "requestID": 42,
          "binarySecurityToken": "token",
          "secret": "secret"
        }"#;
        let pcsid_body = r#"{
          "requestID": 77,
          "binarySecurityToken": "ptoken",
          "secret": "psecret"
        }"#;
        let renew_body = r#"{
          "value": {
            "requestID": 88,
            "dispositionMessage": "NOT_COMPLIANT",
            "binarySecurityToken": "rtoken",
            "secret": "rsecret"
          }
        }"#;

        let csr_mock = server.mock(|when, then| {
            when.method(POST)
                .path("/compliance")
                .header("OTP", "123456");
            then.status(200)
                .header("content-type", "application/json")
                .body(ccsid_body);
        });
        let pcsid_mock = server.mock(|when, then| {
            when.method(POST)
                .path("/production/csids")
                .json_body(serde_json::json!({"compliance_request_id": "42"}));
            then.status(200)
                .header("content-type", "application/json")
                .body(pcsid_body);
        });
        // The renewal's own credentials authenticate the checks and the exchange.
        let renewed_auth = "Basic cnRva2VuOnJzZWNyZXQ=";
        let check_mock = server.mock(|when, then| {
            when.method(POST)
                .path("/compliance/invoices")
                .header("Authorization", renewed_auth);
            then.status(200)
                .header("content-type", "application/json")
                .body(r#"{"validationResults":{"status":"PASS"}}"#);
        });
        let final_mock = server.mock(|when, then| {
            when.method(POST)
                .path("/production/csids")
                .header("Authorization", renewed_auth)
                .json_body(serde_json::json!({"compliance_request_id": "88"}));
            then.status(200)
                .header("content-type", "application/json")
                .body(r#"{"requestID": 99, "binarySecurityToken": "ntoken", "secret": "nsecret"}"#);
        });
        let renew_mock = server.mock(|when, then| {
            when.method(PATCH)
                .path("/production/csids")
                .header("accept-language", "ar");
            then.status(428)
                .header("content-type", "application/json")
                .body(renew_body);
        });

        let rt = tokio::runtime::Runtime::new().expect("runtime");
        rt.block_on(async {
            let client = local_client(endpoint);
            let csr = build_csr();
            let ccsid = client
                .request_compliance_csid(&csr, "123456")
                .await
                .expect("ccsid");
            assert_eq!(ccsid.request_id(), Some("42"));

            let pcsid = client.request_production_csid(&ccsid).await.expect("pcsid");
            assert_eq!(pcsid.request_id(), Some("77"));

            let renewed = client
                .renew_csid(&pcsid, &csr, "123456", Some("ar"))
                .await
                .expect("renew");
            let compliance =
                ComplianceCsid::new(ccsid.env(), Some("88".into()), "rtoken", "rsecret");
            assert_eq!(
                renewed,
                RenewalOutcome::ComplianceRequired(compliance.clone())
            );

            // The checks and the final exchange take them as they are.
            let simplified = build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Simplified));
            client
                .check_invoice_compliance(&simplified, &compliance)
                .await
                .expect("compliance check")
                .ensure_accepted()
                .expect("compliant");
            let production = client
                .request_production_csid(&compliance)
                .await
                .expect("renewed pcsid");
            assert_eq!(production.request_id(), Some("99"));

            csr_mock.assert();
            pcsid_mock.assert();
            renew_mock.assert();
            check_mock.assert();
            final_mock.assert();
        });
    }

    #[test]
    fn report_handles_unauthorized_and_not_acceptable() {
        let server = match try_start_server() {
            Some(server) => server,
            None => return,
        };
        let endpoint = server.base_url();
        let unauthorized = r#"{"status":401,"error":"Unauthorized","message":"nope"}"#;

        let mut unauthorized_mock = server.mock(|when, then| {
            when.method(POST).path("/invoices/reporting/single");
            then.status(401)
                .header("content-type", "application/json")
                .body(unauthorized);
        });

        let not_acceptable_mock = server.mock(|when, then| {
            when.method(POST).path("/invoices/reporting/single");
            then.status(406).body("nope");
        });

        let rt = tokio::runtime::Runtime::new().expect("runtime");
        rt.block_on(async {
            let client = local_client(endpoint);
            let invoice = build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Simplified));
            let creds = CsidCredentials::new(Environment::NonProduction, None, "token", "secret");

            let result = client
                .report_simplified_invoice(&invoice, &creds, None)
                .await;
            assert!(matches!(result, Err(ZatcaError::Response(ref e)) if e.http_status() == 401));

            unauthorized_mock.delete();

            let result = client
                .report_simplified_invoice(&invoice, &creds, None)
                .await;
            assert!(matches!(result, Err(ZatcaError::Response(ref e)) if e.http_status() == 406));

            not_acceptable_mock.assert();
        });
    }

    #[test]
    fn report_and_clear_handle_server_error_and_unauthorized() {
        let server = match try_start_server() {
            Some(server) => server,
            None => return,
        };
        let endpoint = server.base_url();

        let report_mock = server.mock(|when, then| {
            when.method(POST).path("/invoices/reporting/single");
            then.status(500)
                .header("content-type", "application/json")
                .body(r#"{"category":"Server","code":"ERR","message":"boom"}"#);
        });

        let clear_mock = server.mock(|when, then| {
            when.method(POST).path("/invoices/clearance/single");
            then.status(401)
                .header("content-type", "application/json")
                .body(r#"{"status":401,"error":"Unauthorized","message":"nope"}"#);
        });

        let rt = tokio::runtime::Runtime::new().expect("runtime");
        rt.block_on(async {
            let client = local_client(endpoint);
            let simplified = build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Simplified));
            let standard = build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Standard));
            let pcsid = CsidCredentials::new(Environment::NonProduction, None, "token", "secret");

            let result = client
                .report_simplified_invoice(&simplified, &pcsid, None)
                .await;
            assert!(matches!(result, Err(ZatcaError::Response(ref e)) if e.http_status() == 500));

            let result = client.clear_standard_invoice(&standard, &pcsid, None).await;
            assert!(matches!(result, Err(ZatcaError::Response(ref e)) if e.http_status() == 401));

            report_mock.assert();
            clear_mock.assert();
        });
    }

    #[test]
    fn clear_and_compliance_error_paths() {
        let server = match try_start_server() {
            Some(server) => server,
            None => return,
        };
        let endpoint = server.base_url();

        let clear_mock = server.mock(|when, then| {
            when.method(POST).path("/invoices/clearance/single");
            then.status(200).body("not json");
        });

        let compliance_mock = server.mock(|when, then| {
            when.method(POST).path("/compliance/invoices");
            then.status(500)
                .header("content-type", "application/json")
                .body(r#"{"category":"Server","code":"ERR","message":"boom"}"#);
        });

        let rt = tokio::runtime::Runtime::new().expect("runtime");
        rt.block_on(async {
            let client = local_client(endpoint);
            let standard = build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Standard));
            let simplified = build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Simplified));
            let pcsid = CsidCredentials::new(Environment::NonProduction, None, "token", "secret");
            let ccsid = CsidCredentials::new(Environment::NonProduction, None, "token", "secret");

            let result = client.clear_standard_invoice(&standard, &pcsid, None).await;
            assert!(matches!(result, Err(ZatcaError::ResponseDecode { .. })));

            let result = client.check_invoice_compliance(&simplified, &ccsid).await;
            assert!(matches!(result, Err(ZatcaError::Response(ref e)) if e.http_status() == 500));

            clear_mock.assert();
            compliance_mock.assert();
        });
    }

    #[test]
    fn report_classifies_conflict_as_duplicate() {
        let server = match try_start_server() {
            Some(server) => server,
            None => return,
        };
        let endpoint = server.base_url();
        let body = r#"{
          "validationResults": {
            "infoMessages": [],
            "warningMessages": [],
            "errorMessages": [],
            "status": "PASS"
          },
          "reportingStatus": "REPORTED",
          "clearanceStatus": null,
          "qrSellertStatus": null,
          "qrBuyertStatus": null
        }"#;

        let report_mock = server.mock(|when, then| {
            when.method(POST).path("/invoices/reporting/single");
            then.status(409)
                .header("content-type", "application/json")
                .body(body);
        });

        let rt = tokio::runtime::Runtime::new().expect("runtime");
        rt.block_on(async {
            let client = local_client(endpoint);
            let invoice = build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Simplified));
            let pcsid = CsidCredentials::new(Environment::NonProduction, None, "token", "secret");

            let result = client
                .report_simplified_invoice(&invoice, &pcsid, None)
                .await;
            let response = result.expect("duplicate is not an error");
            assert_eq!(response.http_status(), Some(409));
            assert_eq!(response.outcome(), InvoiceOutcome::Duplicate);
            response
                .ensure_accepted()
                .expect("duplicate counts as accepted");

            report_mock.assert();
        });
    }

    #[test]
    fn clear_handles_server_error() {
        let server = match try_start_server() {
            Some(server) => server,
            None => return,
        };
        let endpoint = server.base_url();

        let clear_mock = server.mock(|when, then| {
            when.method(POST).path("/invoices/clearance/single");
            then.status(500)
                .header("content-type", "application/json")
                .body(r#"{"category":"Server","code":"ERR","message":"boom"}"#);
        });

        let rt = tokio::runtime::Runtime::new().expect("runtime");
        rt.block_on(async {
            let client = local_client(endpoint);
            let invoice = build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Standard));
            let pcsid = CsidCredentials::new(Environment::NonProduction, None, "token", "secret");

            let result = client.clear_standard_invoice(&invoice, &pcsid, None).await;
            assert!(matches!(result, Err(ZatcaError::Response(ref e)) if e.http_status() == 500));

            clear_mock.assert();
        });
    }

    #[test]
    fn compliance_handles_unauthorized() {
        let server = match try_start_server() {
            Some(server) => server,
            None => return,
        };
        let endpoint = server.base_url();

        let compliance_mock = server.mock(|when, then| {
            when.method(POST).path("/compliance/invoices");
            then.status(401)
                .header("content-type", "application/json")
                .body(r#"{"status":401,"error":"Unauthorized","message":"nope"}"#);
        });

        let rt = tokio::runtime::Runtime::new().expect("runtime");
        rt.block_on(async {
            let client = local_client(endpoint);
            let invoice = build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Simplified));
            let ccsid = CsidCredentials::new(Environment::NonProduction, None, "token", "secret");

            let result = client.check_invoice_compliance(&invoice, &ccsid).await;
            assert!(matches!(result, Err(ZatcaError::Response(ref e)) if e.http_status() == 401));

            compliance_mock.assert();
        });
    }

    #[test]
    fn csid_requests_handle_invalid_and_unauthorized() {
        let server = match try_start_server() {
            Some(server) => server,
            None => return,
        };
        let endpoint = server.base_url();

        let csr_mock = server.mock(|when, then| {
            when.method(POST).path("/compliance");
            then.status(400).body("bad");
        });

        let pcsid_mock = server.mock(|when, then| {
            when.method(POST).path("/production/csids");
            then.status(400).body("bad");
        });

        let renew_mock = server.mock(|when, then| {
            when.method(PATCH).path("/production/csids");
            then.status(401)
                .header("content-type", "application/json")
                .body(r#"{"status":401,"error":"Unauthorized","message":"nope"}"#);
        });

        let rt = tokio::runtime::Runtime::new().expect("runtime");
        rt.block_on(async {
            let client = local_client(endpoint);
            let csr = build_csr();

            let result = client.request_compliance_csid(&csr, "123456").await;
            assert!(matches!(result, Err(ZatcaError::Response(ref e)) if e.http_status() == 400));

            let ccsid = CsidCredentials::new(
                Environment::NonProduction,
                Some("10".into()),
                "token",
                "secret",
            );
            let result = client.request_production_csid(&ccsid).await;
            assert!(matches!(result, Err(ZatcaError::Response(ref e)) if e.http_status() == 400));

            let pcsid = CsidCredentials::new(
                Environment::NonProduction,
                Some("11".into()),
                "token",
                "secret",
            );
            let result = client.renew_csid(&pcsid, &csr, "123456", None).await;
            assert!(matches!(result, Err(ZatcaError::Unauthorized(_))));

            csr_mock.assert();
            pcsid_mock.assert();
            renew_mock.assert();
        });
    }

    #[test]
    fn compliance_and_renew_invalid_response_paths() {
        let server = match try_start_server() {
            Some(server) => server,
            None => return,
        };
        let endpoint = server.base_url();

        let compliance_mock = server.mock(|when, then| {
            when.method(POST).path("/compliance/invoices");
            then.status(200).body("not json");
        });

        let renew_mock = server.mock(|when, then| {
            when.method(PATCH).path("/production/csids");
            then.status(418).body("nope");
        });

        let rt = tokio::runtime::Runtime::new().expect("runtime");
        rt.block_on(async {
            let client = local_client(endpoint);
            let invoice = build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Simplified));
            let ccsid = CsidCredentials::new(Environment::NonProduction, None, "token", "secret");
            let pcsid = CsidCredentials::new(
                Environment::NonProduction,
                Some("1".into()),
                "token",
                "secret",
            );
            let csr = build_csr();

            let result = client.check_invoice_compliance(&invoice, &ccsid).await;
            assert!(matches!(result, Err(ZatcaError::ResponseDecode { .. })));

            let result = client.renew_csid(&pcsid, &csr, "123456", None).await;
            assert!(matches!(result, Err(ZatcaError::Response(ref e)) if e.http_status() == 418));

            compliance_mock.assert();
            renew_mock.assert();
        });
    }

    #[test]
    fn csid_requests_handle_invalid_json() {
        let server = match try_start_server() {
            Some(server) => server,
            None => return,
        };
        let endpoint = server.base_url();

        let csr_mock = server.mock(|when, then| {
            when.method(POST).path("/compliance");
            then.status(200).body("not json");
        });

        let pcsid_mock = server.mock(|when, then| {
            when.method(POST).path("/production/csids");
            then.status(200).body("not json");
        });

        let rt = tokio::runtime::Runtime::new().expect("runtime");
        rt.block_on(async {
            let client = local_client(endpoint);
            let csr = build_csr();

            let result = client.request_compliance_csid(&csr, "123456").await;
            assert!(matches!(result, Err(ZatcaError::ResponseDecode { .. })));

            let ccsid = CsidCredentials::new(
                Environment::NonProduction,
                Some("10".into()),
                "token",
                "secret",
            );
            let result = client.request_production_csid(&ccsid).await;
            assert!(matches!(result, Err(ZatcaError::ResponseDecode { .. })));

            csr_mock.assert();
            pcsid_mock.assert();
        });
    }

    pub(super) fn build_csr() -> Csr {
        let config_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/csr-configs/csr-config-example-EN.properties");
        let csr_props = std::fs::read_to_string(&config_path).expect("read csr config");
        let csr_config = csr_props.parse::<CsrProperties>().expect("csr config");
        let key = crate::csr::SigningKey::generate();
        csr_config
            .build(&key, Environment::NonProduction)
            .expect("csr build")
    }

    pub(super) fn build_signed_invoice(invoice_type: InvoiceType) -> SignedInvoice {
        let seller = Party::<SellerRole>::new(
            "Acme Inc",
            Address::new(
                CountryCode::parse("SAU").expect("country code"),
                "Riyadh",
                "King Fahd",
                "1234",
                "12222",
            )
            .with_additional_number("5678"),
            "301121971500003".parse().unwrap(),
            None,
        );

        let line_item = LineItem::new(
            "Item",
            crate::Decimal::from(1),
            "PCE",
            crate::Decimal::from(100),
            crate::Decimal::from(15),
            VatCategory::Standard,
        )
        .unwrap();

        let mut builder = InvoiceBuilder::new(invoice_type);
        builder = builder
            .id("INV-TEST-1")
            .uuid("uuid-test-1".parse().unwrap())
            .issue_datetime("2024-01-01T12:30:00Z".parse().unwrap())
            .currency("SAR".parse().unwrap())
            .previous_invoice_hash("hash".parse().unwrap())
            .invoice_counter(0)
            .seller(seller)
            .payment_means(crate::invoice::PaymentMeans::new("10"))
            .line_item(line_item);
        let invoice = builder.build().expect("build invoice");

        let signer = crate::invoice::sign::InvoiceSigner::from_der(
            include_bytes!("../tests/fixtures/sdk-parity/credentials/certificate.der"),
            include_bytes!("../tests/fixtures/sdk-parity/credentials/private-key.der"),
        )
        .unwrap();
        invoice.sign(&signer).expect("sign invoice")
    }
}

#[cfg(test)]
#[path = "api/response_tests.rs"]
mod response_tests;
