use super::{ValidationResponse, ZatcaError};
use base64ct::{Base64, Encoding};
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
        /// The simplified invoice was reported.
        Reported => "REPORTED",
        /// The simplified invoice was rejected and not reported.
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
    /// compliance `PASS`/`WARNING`) with no error messages.
    Accepted,
    /// The endpoint explicitly rejected the invoice (`NOT_REPORTED`,
    /// `NOT_CLEARED`, or a compliance `ERROR`).
    Rejected,
    /// Missing, unrecognized, contradictory, or detached response context.
    Unknown,
    /// ZATCA already accepted an invoice with the same hash: HTTP 208 from
    /// clearance or HTTP 409 from reporting. Classified from the HTTP status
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
}

impl InvoiceOperation {
    /// HTTP status ZATCA uses to report an already accepted invoice hash.
    fn duplicate_status(self) -> Option<u16> {
        match self {
            Self::Clearance => Some(208),
            Self::Reporting => Some(409),
            Self::Compliance => None,
        }
    }
}

/// An HTTP response retained on failure, including unrecognized gateway fields.
///
/// `Debug` leaves out the text of the body.
#[derive(Clone, PartialEq, Eq)]
pub struct HttpResponseError {
    pub(super) retry_after: Option<std::time::Duration>,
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

impl ValidationResponse {
    /// Decodes the response to `operation` from its HTTP status and body.
    ///
    /// To read a response later, for example after a restart, store the operation,
    /// the HTTP status and the exact body bytes. This then gives the same result as
    /// the first time, without the client, the invoice or the credentials.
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
    /// - [`ZatcaError::Response`] for a non-2xx status, except the duplicate status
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
        let failed = |validation_response| {
            Box::new(HttpResponseError {
                retry_after: None,
                http_status: status,
                body,
                validation_response,
            })
        };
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

    fn empty(status: u16, operation: InvoiceOperation) -> Self {
        Self {
            http_status: Some(status),
            operation: Some(operation),
            cleared_invoice: None,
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

    /// Classify only the invoked operation; unfamiliar or contradictory evidence is unknown.
    /// Warnings alone do not prevent acceptance. A compliance pass is not production acceptance.
    pub fn outcome(&self) -> InvoiceOutcome {
        if self
            .operation
            .zip(self.http_status)
            .is_some_and(|(operation, status)| operation.duplicate_status() == Some(status))
        {
            return InvoiceOutcome::Duplicate;
        }
        let verdict = match self.operation {
            Some(InvoiceOperation::Reporting) => match self.reporting_status() {
                Some(ReportingStatus::Reported) => Some(true),
                Some(ReportingStatus::NotReported) => Some(false),
                _ => None,
            },
            Some(InvoiceOperation::Clearance) => match self.clearance_status() {
                Some(ClearanceStatus::Cleared) => Some(true),
                Some(ClearanceStatus::NotCleared) => Some(false),
                _ => None,
            },
            Some(InvoiceOperation::Compliance) => match self.validation_results().status() {
                Some(ValidationStatus::Pass | ValidationStatus::Warning) => Some(true),
                Some(ValidationStatus::Error) => Some(false),
                _ => None,
            },
            None => None,
        };
        if verdict == Some(false) {
            return InvoiceOutcome::Rejected;
        }
        if verdict == Some(true) {
            if self.validation_results().status() == Some(&ValidationStatus::Error)
                || !self.validation_results().error_messages().is_empty()
            {
                return InvoiceOutcome::Unknown;
            }
            return InvoiceOutcome::Accepted;
        }
        InvoiceOutcome::Unknown
    }

    /// Fail for rejected or unknown outcomes, retaining the response for inspection.
    /// A [`InvoiceOutcome::Duplicate`] counts as accepted.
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
    pub fn cleared_invoice_base64(&self) -> Option<&str> {
        self.cleared_invoice.as_deref()
    }

    /// Decode the returned invoice without XML parsing, normalization, or signature verification.
    /// Missing content returns `None`; empty, invalid base64, NUL, or invalid UTF-8 content is an error.
    ///
    /// # Errors
    /// Returns [`ZatcaError::ClearedInvoice`] if the field is not valid base64 or
    /// decodes to empty content, content containing NUL, or invalid UTF-8.
    pub fn cleared_invoice_xml(&self) -> Result<Option<String>, ZatcaError> {
        let Some(encoded) = self.cleared_invoice_base64() else {
            return Ok(None);
        };
        let fail = |message: String| ZatcaError::ClearedInvoice {
            http_status: self.http_status(),
            message,
        };
        let bytes = Base64::decode_vec(encoded).map_err(|e| fail(e.to_string()))?;
        if bytes.is_empty() {
            return Err(fail("empty cleared invoice".into()));
        }
        if bytes.contains(&0) {
            return Err(fail(
                "cleared invoice contains NUL, which is not valid XML text".into(),
            ));
        }
        String::from_utf8(bytes)
            .map(Some)
            .map_err(|e| fail(e.to_string()))
    }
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
fn lenient_duplicate(body: &str, status: u16, operation: InvoiceOperation) -> ValidationResponse {
    let mut value = match serde_json::from_str::<serde_json::Value>(body) {
        Ok(serde_json::Value::Object(map)) => map,
        _ => return ValidationResponse::empty(status, operation),
    };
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
        Err(_) => ValidationResponse::empty(status, operation),
    }
}
