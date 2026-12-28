use super::{ValidationResponse, ZatcaError};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::{convert::Infallible, fmt, str::FromStr};

/// Defines a non-exhaustive wire-status enum with an `Other(String)` fallback.
macro_rules! wire_enum {
    (
        $(#[$meta:meta])*
        $name:ident {
            $( $(#[$vmeta:meta])* $variant:ident => $wire:literal, )+
        }
    ) => {
        $(#[$meta])*
        ///
        /// Parsing is infallible and exact (case-sensitive): an unrecognized value
        /// becomes `Other` holding the raw text, so [`as_str`](Self::as_str),
        /// [`Display`](std::fmt::Display) and serde serialization reproduce the
        /// value exactly as ZATCA sent it. Parsing never puts a value that has a
        /// named variant into `Other`.
        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum $name {
            $(
                $(#[$vmeta])*
                ///
                #[doc = concat!("Wire value `", $wire, "`.")]
                $variant,
            )+
            /// A value not recognized by this version of the crate, preserved verbatim.
            Other(String),
        }

        impl $name {
            /// Returns the value as it appears on the wire.
            pub fn as_str(&self) -> &str {
                match self {
                    $(Self::$variant => $wire,)+
                    Self::Other(value) => value,
                }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl From<&str> for $name {
            fn from(value: &str) -> Self {
                match value {
                    $($wire => Self::$variant,)+
                    other => Self::Other(other.to_owned()),
                }
            }
        }

        impl From<String> for $name {
            fn from(value: String) -> Self {
                match value.as_str() {
                    $($wire => Self::$variant,)+
                    _ => Self::Other(value),
                }
            }
        }

        impl FromStr for $name {
            type Err = Infallible;
            fn from_str(value: &str) -> Result<Self, Self::Err> {
                Ok(Self::from(value))
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(self.as_str())
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                String::deserialize(deserializer).map(Self::from)
            }
        }
    };
}

wire_enum! {
    /// `reportingStatus` of a reporting response.
    ReportingStatus {
        /// The invoice was reported.
        Reported => "REPORTED",
        /// The invoice was rejected and not reported.
        NotReported => "NOT_REPORTED",
    }
}

wire_enum! {
    /// `clearanceStatus` of a clearance response.
    ClearanceStatus {
        /// The standard invoice was cleared.
        Cleared => "CLEARED",
        /// The standard invoice was rejected and not cleared.
        NotCleared => "NOT_CLEARED",
    }
}

wire_enum! {
    /// Overall `validationResults.status`, or the `status` of one validation message.
    ValidationStatus {
        /// Validation passed.
        Pass => "PASS",
        /// Validation passed with warnings.
        Warning => "WARNING",
        /// Validation failed.
        Error => "ERROR",
    }
}

wire_enum! {
    /// The `type` of a validation message.
    MessageType {
        /// An informational message.
        Info => "INFO",
        /// A warning message.
        Warning => "WARNING",
        /// An error message.
        Error => "ERROR",
    }
}

/// Outcome of the invoked operation. Compliance acceptance only means the check passed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum InvoiceOutcome {
    /// The endpoint confirmed acceptance (`REPORTED`, `CLEARED`, or a
    /// compliance `PASS`/`WARNING`) with a 2xx status and no error messages.
    Accepted,
    /// The endpoint explicitly rejected the invoice (`NOT_REPORTED`,
    /// `NOT_CLEARED`, or a compliance `ERROR`) with a 2xx status or HTTP 400.
    Rejected,
    /// Missing, unrecognized, contradictory, or detached response context, such as an error
    /// status with a body that says that the invoice is accepted.
    Unknown,
    /// ZATCA already accepted an invoice with the same hash: HTTP 208 from
    /// clearance or HTTP 409 from reporting a simplified invoice. Classified from the HTTP status
    /// alone, because duplicate bodies can be empty or carry stale statuses
    /// such as `NOT_REPORTED`. Treat the invoice as accepted and stop resending it.
    Duplicate,
}

/// The kind of invoice request a response answers, which decides how to read it.
///
/// Store it with the response to decode that later with
/// [`ValidationResponse::decode_response`]. The name of the variant is a stable
/// serde format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum InvoiceOperation {
    /// Reporting of a simplified invoice (`invoices/reporting/single`).
    Reporting,
    /// Clearance of a standard invoice (`invoices/clearance/single`).
    Clearance,
    /// A compliance check with compliance credentials (`compliance/invoices`).
    Compliance,
    /// Reporting of a standard invoice while ZATCA has disabled clearance
    /// (`invoices/reporting/single`). Unlike for [`Self::Reporting`], HTTP 409 is an error:
    /// ZATCA describes it as a duplicate only for simplified invoices.
    StandardReporting,
}

impl InvoiceOperation {
    pub(super) fn path(self) -> &'static str {
        match self {
            Self::Reporting | Self::StandardReporting => "invoices/reporting/single",
            Self::Clearance => "invoices/clearance/single",
            Self::Compliance => "compliance/invoices",
        }
    }

    /// HTTP status ZATCA uses to report an already accepted invoice hash.
    fn duplicate_status(self) -> Option<u16> {
        match self {
            Self::Clearance => Some(208),
            Self::Reporting => Some(409),
            Self::StandardReporting | Self::Compliance => None,
        }
    }
}

/// An HTTP response retained on failure, including unrecognized gateway fields.
///
/// `Debug` leaves out the text of the body.
#[derive(Clone, PartialEq, Eq)]
pub struct HttpResponseError {
    pub(super) retry_after: Option<std::time::Duration>,
    /// Whether the request had an OTP, so that it cannot be sent again.
    pub(super) had_otp: bool,
    http_status: u16,
    body: String,
    validation_response: Option<ValidationResponse>,
}

// Manual impl: the body can have an invoice.
impl fmt::Debug for HttpResponseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HttpResponseError")
            .field("http_status", &self.http_status)
            .field("body_bytes", &self.body.len())
            .field("validation_response", &self.validation_response)
            .finish_non_exhaustive()
    }
}

impl HttpResponseError {
    pub(super) fn new(http_status: u16, body: String) -> Self {
        let validation_response = serde_json::from_str(&body).ok();
        Self {
            retry_after: None,
            had_otp: false,
            http_status,
            body,
            validation_response,
        }
    }
    /// Returns the HTTP status code of the response.
    pub fn http_status(&self) -> u16 {
        self.http_status
    }
    /// Response text, including fields not represented by the typed validation response.
    ///
    /// Bytes that are not UTF-8 are replaced. For a request for credentials, it is without a
    /// token or secret, and all of it is `<redacted>` if the response should have had them.
    /// For the exact body, use [`ZatcaClient::send`](super::ZatcaClient::send).
    pub fn body(&self) -> &str {
        &self.body
    }
    /// Returns the body parsed as a [`ValidationResponse`], if it was one.
    pub fn validation_response(&self) -> Option<&ValidationResponse> {
        self.validation_response.as_ref()
    }
}

impl fmt::Display for HttpResponseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.http_status.fmt(f)
    }
}

/// Whether an answer with this status can leave open if ZATCA has the invoice, so that sending it
/// again tells. Any other status is a refusal, or is not settled by sending the invoice again.
pub(super) fn leaves_outcome_open(http_status: u16) -> bool {
    matches!(http_status, 200..=299 | 429 | 500..=599)
}

impl ValidationResponse {
    /// Decodes the response to `operation` from its HTTP status and body.
    ///
    /// To read a response later, for example after a restart, store the operation,
    /// the HTTP status and the exact body bytes. This then gives the same result as
    /// the first time, without the client, the invoice or the credentials. The body has to be
    /// complete: for one that broke off, use
    /// [`decode_http_response`](Self::decode_http_response).
    ///
    /// The native client and [`InvoiceRequest::decode`](super::InvoiceRequest::decode)
    /// use this too, so all three agree. Pass the status the server sent: a status
    /// or operation inside the body is ignored. Nothing is sent, and the response
    /// is not proven to come from ZATCA.
    ///
    /// A decoded response can still be a rejection: check
    /// [`outcome`](Self::outcome).
    ///
    /// # Errors
    /// - [`ZatcaError::InvalidResponse`] if `status` is not a valid HTTP status code.
    /// - [`ZatcaError::ClearanceDisabled`] for a clearance with HTTP 303 and the message of
    ///   ZATCA that clearance is disabled.
    /// - [`ZatcaError::Response`] for any other non-2xx status, except the duplicate status
    ///   of `operation` (see [`InvoiceOutcome::Duplicate`]).
    /// - [`ZatcaError::ResponseEncoding`] if a 2xx body is not UTF-8 text.
    /// - [`ZatcaError::ResponseDecode`] if a 2xx body is not a valid validation response.
    ///
    /// The duplicate status never gives an error, whatever the body is: a clearance 208
    /// that is not UTF-8 text or not JSON is still a duplicate.
    ///
    /// # Examples
    /// ```rust
    /// use fatoora_core::api::{InvoiceOperation, InvoiceOutcome, ValidationResponse};
    ///
    /// // Loaded from your database.
    /// let operation = InvoiceOperation::Reporting;
    /// let (status, body) = (200, br#"{"validationResults":{"status":"PASS"},"reportingStatus":"REPORTED"}"#);
    ///
    /// let response = ValidationResponse::decode_response(operation, status, body)?;
    /// assert_eq!(response.outcome(), InvoiceOutcome::Accepted);
    /// # Ok::<(), fatoora_core::api::ZatcaError>(())
    /// ```
    pub fn decode_response(
        operation: InvoiceOperation,
        status: u16,
        body: &[u8],
    ) -> Result<Self, ZatcaError> {
        super::prepared::check_status(status)?;
        let is_text = std::str::from_utf8(body).is_ok();
        let body = String::from_utf8_lossy(body).into_owned();
        let parsed = serde_json::from_str::<Self>(&body).map(|mut parsed| {
            parsed.http_status = Some(status);
            parsed.operation = Some(operation);
            parsed
        });
        if operation.duplicate_status() == Some(status) {
            // Duplicate bodies are inconsistent (empty, partial, or without
            // `validationResults`); the status alone establishes the outcome.
            return Ok(parsed.unwrap_or_else(|_| lenient_duplicate(&body, status, operation)));
        }
        let clearance_disabled = operation == InvoiceOperation::Clearance
            && status == 303
            && says_clearance_disabled(&body);
        let failed = |validation_response| {
            Box::new(HttpResponseError {
                retry_after: None,
                had_otp: false,
                http_status: status,
                body,
                validation_response,
            })
        };
        if clearance_disabled {
            return Err(ZatcaError::ClearanceDisabled(failed(None)));
        }
        if !(200..300).contains(&status) {
            return Err(ZatcaError::Response(failed(parsed.ok())));
        }
        if !is_text {
            return Err(ZatcaError::ResponseEncoding(failed(None)));
        }
        parsed.map_err(|error| ZatcaError::ResponseDecode {
            response: failed(None),
            message: json_problem(&error),
        })
    }

    /// Decodes the response to `operation`, also if its body is not
    /// [complete](super::HttpResponse::is_complete).
    ///
    /// For a complete response this is [`decode_response`](Self::decode_response), and an
    /// error also has the time to [wait](super::HttpResponse::retry_after) from the headers.
    /// Use it for a stored response of which part of the body is missing: `decode_response`
    /// would take those bytes for the whole answer. Give a body that was above the limit its
    /// [limit](super::HttpResponse::exceeded_limit) again with
    /// [`too_large`](super::HttpResponse::too_large), so that the error is the same as before.
    ///
    /// An error status is read from the status alone if the body is not complete, except
    /// HTTP 400 and 409, and HTTP 303 for a clearance: their body says more, and the same
    /// request gives it again. So an incomplete response is never a duplicate.
    ///
    /// # Errors
    /// The same as [`decode_response`](Self::decode_response), and
    /// [`ZatcaError::ResponseRead`] or [`ZatcaError::ResponseTooLarge`] if a body that matters
    /// is not complete.
    ///
    /// # Examples
    /// ```rust
    /// use fatoora_core::api::{HttpResponse, InvoiceOperation, ValidationResponse, ZatcaError};
    ///
    /// // Loaded from your database. The connection broke before the end of the body.
    /// let (operation, status, body, is_complete) = (InvoiceOperation::Clearance, 208, "{", false);
    ///
    /// let mut response = HttpResponse::new(status, [], body);
    /// if !is_complete {
    ///     response = response.interrupted("the stored body is incomplete");
    /// }
    /// let error = ValidationResponse::decode_http_response(operation, &response).unwrap_err();
    /// assert!(matches!(error, ZatcaError::ResponseRead { http_status: 208, .. }));
    /// assert!(error.should_resend_to_confirm());
    /// ```
    pub fn decode_http_response(
        operation: InvoiceOperation,
        response: &super::HttpResponse,
    ) -> Result<Self, ZatcaError> {
        response.decode_with(
            |status| match status {
                400 | 409 => false,
                303 => operation != InvoiceOperation::Clearance,
                _ => !super::prepared::is_success(status),
            },
            |status, body| Self::decode_response(operation, status, body),
        )
    }

    fn empty(status: u16, operation: InvoiceOperation) -> Self {
        Self {
            http_status: Some(status),
            operation: Some(operation),
            cleared_invoice: None,
            cleared_invoice_unreadable: false,
            validation_results: super::ValidationResults::default(),
            reporting_status: None,
            clearance_status: None,
            qr_seller_status: None,
            qr_buyer_status: None,
        }
    }

    /// Actual HTTP status, or `None` for a standalone deserialized JSON body.
    pub fn http_status(&self) -> Option<u16> {
        self.http_status
    }

    /// The one decision about the invoice, from the operation, the HTTP status and the body
    /// together. Unfamiliar or contradictory evidence is unknown. Warnings alone do not prevent
    /// acceptance. A compliance pass is not production acceptance.
    ///
    /// The body counts only as far as the status allows:
    ///
    /// - The duplicate status of the operation is [`InvoiceOutcome::Duplicate`], whatever the
    ///   body says.
    /// - A 2xx status is what the body says.
    /// - HTTP 400 is [`InvoiceOutcome::Rejected`] if the body says so too, and otherwise unknown.
    /// - Any other status is unknown: HTTP 401 is about the credentials, and after HTTP 429 or
    ///   5xx ZATCA may have the invoice.
    ///
    /// So the [response of an error](HttpResponseError::validation_response) is never accepted,
    /// and agrees with [`ZatcaError::outcome`], which is `None` where this is unknown because
    /// the status says nothing about the invoice.
    pub fn outcome(&self) -> InvoiceOutcome {
        if self
            .operation
            .zip(self.http_status)
            .is_some_and(|(operation, status)| operation.duplicate_status() == Some(status))
        {
            return InvoiceOutcome::Duplicate;
        }
        let says_error = self.validation_results().status() == Some(&ValidationStatus::Error)
            || !self.validation_results().error_messages().is_empty();
        match (self.http_status, self.body_verdict()) {
            (Some(200..=299), Some(true)) if !says_error => InvoiceOutcome::Accepted,
            (Some(200..=299 | 400), Some(false)) => InvoiceOutcome::Rejected,
            _ => InvoiceOutcome::Unknown,
        }
    }

    /// What the body alone says about the invoked operation: accepted, rejected or nothing.
    fn body_verdict(&self) -> Option<bool> {
        match self.operation? {
            InvoiceOperation::Reporting | InvoiceOperation::StandardReporting => {
                match self.reporting_status()? {
                    ReportingStatus::Reported => Some(true),
                    ReportingStatus::NotReported => Some(false),
                    ReportingStatus::Other(_) => None,
                }
            }
            InvoiceOperation::Clearance => match self.clearance_status()? {
                ClearanceStatus::Cleared => Some(true),
                ClearanceStatus::NotCleared => Some(false),
                ClearanceStatus::Other(_) => None,
            },
            InvoiceOperation::Compliance => match self.validation_results().status()? {
                ValidationStatus::Pass | ValidationStatus::Warning => Some(true),
                ValidationStatus::Error => Some(false),
                ValidationStatus::Other(_) => None,
            },
        }
    }

    /// Whether ZATCA may have the reported or cleared invoice, and sending the same signed XML
    /// again is the way to find out: the [outcome](Self::outcome) is
    /// [`InvoiceOutcome::Unknown`].
    ///
    /// If the second answer is the same, look into it yourself. ZATCA only recognises a
    /// duplicate for 24 hours: ask ZATCA about an older one. The client never sends anything
    /// again on its own. For a request without a response, see
    /// [`ZatcaError::should_resend_to_confirm`].
    ///
    /// It is `false` for a compliance check, which neither reports nor clears the invoice, and for
    /// the [response of a refusal](HttpResponseError::validation_response), such as HTTP 400, or
    /// HTTP 409 for a reported standard invoice. For the response of an HTTP 429 or 5xx it is
    /// `true`, whatever the body says. It is
    /// also `false` for a deserialized response, which has lost its HTTP status and operation:
    /// use [`decode_response`](Self::decode_response) for a stored one.
    pub fn should_resend_to_confirm(&self) -> bool {
        let submitted = matches!(
            self.operation,
            Some(
                InvoiceOperation::Reporting
                    | InvoiceOperation::Clearance
                    | InvoiceOperation::StandardReporting
            )
        );
        submitted
            && self.http_status.is_some_and(leaves_outcome_open)
            && self.outcome() == InvoiceOutcome::Unknown
    }

    /// Fail for rejected or unknown outcomes, retaining the response for inspection.
    /// A [`InvoiceOutcome::Duplicate`] counts as accepted. The
    /// [response of an error](HttpResponseError::validation_response) always fails.
    ///
    /// # Errors
    /// Returns [`ZatcaError::NotAccepted`] unless [`ValidationResponse::outcome`]
    /// is [`InvoiceOutcome::Accepted`] or [`InvoiceOutcome::Duplicate`].
    pub fn ensure_accepted(&self) -> Result<(), ZatcaError> {
        if matches!(
            self.outcome(),
            InvoiceOutcome::Accepted | InvoiceOutcome::Duplicate
        ) {
            Ok(())
        } else {
            Err(ZatcaError::NotAccepted(Box::new(self.clone())))
        }
    }

    /// Exact base64 field returned by the gateway; presence does not establish authenticity.
    /// Prefer [`match_cleared_invoice`](Self::match_cleared_invoice), which also compares it
    /// with the submitted invoice, and fails for a duplicate that could not be read. This is
    /// `None` then.
    pub fn cleared_invoice_base64(&self) -> Option<&str> {
        self.cleared_invoice.as_deref()
    }

    /// Decode the returned invoice without XML parsing, normalization, or signature verification.
    /// [`match_cleared_invoice`](Self::match_cleared_invoice) compares it with the submitted one.
    /// Missing content returns `None`; empty, invalid base64, NUL, or invalid UTF-8 content is an error.
    ///
    /// # Errors
    /// Returns [`ZatcaError::ClearedInvoice`] if the field is not valid base64 or
    /// decodes to empty content, content containing NUL, or invalid UTF-8, or if the body of a
    /// clearance 208 could not be read
    /// ([`UnreadableResponse`](super::ClearedInvoiceProblem::UnreadableResponse)). A
    /// deserialized response no longer knows the last one.
    pub fn cleared_invoice_xml(&self) -> Result<Option<String>, ZatcaError> {
        if self.cleared_invoice_unreadable {
            let problem = super::ClearedInvoiceProblem::UnreadableResponse;
            return Err(self.cleared_invoice_error(problem));
        }
        self.cleared_invoice_base64()
            .map(super::cleared::decode_xml)
            .transpose()
            .map_err(|problem| self.cleared_invoice_error(problem))
    }
}

/// The `message` of an HTTP 303 with which ZATCA says that clearance is disabled: the text of
/// its API specification, which has a spelling mistake, and the same text without it.
const CLEARANCE_DISABLED_MESSAGES: [&str; 2] = [
    "Clearance is deactiviated. Please use the /invoices/reporting/single endpoint instead.",
    "Clearance is deactivated. Please use the /invoices/reporting/single endpoint instead.",
];

/// Whether the body of an HTTP 303 has the message of ZATCA. The status proves nothing: a
/// proxy or a login page can redirect too.
fn says_clearance_disabled(body: &str) -> bool {
    let Ok(body) = serde_json::from_str::<serde_json::Value>(body) else {
        return false;
    };
    let message = body.get("message").and_then(|message| message.as_str());
    message.is_some_and(|message| CLEARANCE_DISABLED_MESSAGES.contains(&message.trim()))
}

/// What serde found, without the text of the body, which it can repeat.
fn json_problem(error: &serde_json::Error) -> String {
    let text = error.to_string();
    if text.contains(": string ") {
        let (line, column) = (error.line(), error.column());
        return format!("unexpected text at line {line} column {column}");
    }
    text
}

#[cfg(all(test, not(target_arch = "wasm32")))]
pub(super) async fn read_validation_response(
    response: reqwest::Response,
    operation: InvoiceOperation,
) -> Result<ValidationResponse, ZatcaError> {
    let status = response.status().as_u16();
    let body = response
        .bytes()
        .await
        .map_err(|e| ZatcaError::ResponseRead {
            http_status: status,
            message: e.to_string(),
        })?;
    ValidationResponse::decode_response(operation, status, &body)
}

/// Keep the usable fields of a partial duplicate body, such as a clearance
/// 208 that returns `clearedInvoice` without `validationResults`.
///
/// If the body may have had an invoice that is lost here, the response says so.
fn lenient_duplicate(body: &str, status: u16, operation: InvoiceOperation) -> ValidationResponse {
    let is_clearance = operation == InvoiceOperation::Clearance;
    let mut empty = ValidationResponse::empty(status, operation);
    let mut value = match serde_json::from_str::<serde_json::Value>(body) {
        Ok(serde_json::Value::Object(map)) => map,
        _ => {
            empty.cleared_invoice_unreadable = is_clearance && !body.trim().is_empty();
            return empty;
        }
    };
    match value.get("clearedInvoice") {
        None | Some(serde_json::Value::Null) => {}
        Some(serde_json::Value::String(invoice)) => empty.cleared_invoice = Some(invoice.clone()),
        Some(_) => empty.cleared_invoice_unreadable = is_clearance,
    }
    if !value
        .get("validationResults")
        .is_some_and(serde_json::Value::is_object)
    {
        value.insert("validationResults".into(), serde_json::json!({}));
    }
    match serde_json::from_value::<ValidationResponse>(value.into()) {
        Ok(mut parsed) => {
            parsed.http_status = Some(status);
            parsed.operation = Some(operation);
            parsed
        }
        Err(_) => empty,
    }
}
