//! Owned protocol requests. No transport or input object is retained.
use super::*;
use base64ct::{Base64, Encoding};
use serde_json::Value;

/// An owned HTTP request. Headers include credentials; do not log them.
#[derive(Clone)]
pub struct HttpRequest {
    method: &'static str,
    url: String,
    endpoint: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
    error: Option<String>,
}

impl std::fmt::Debug for HttpRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HttpRequest")
            .field("method", &self.method)
            .finish_non_exhaustive()
    }
}

impl HttpRequest {
    /// Returns the HTTP method (e.g. `POST`, `PATCH`).
    pub fn method(&self) -> &str {
        self.method
    }
    /// Returns the absolute request URL.
    pub fn url(&self) -> &str {
        &self.url
    }
    /// The endpoint of the client that prepared this request, for
    /// [`ZatcaClient::ensure_endpoint`].
    #[doc(hidden)]
    pub fn endpoint(&self) -> &str {
        &self.endpoint
    }
    /// Returns the request headers as `(name, value)` pairs, including the
    /// `Authorization` header when credentials are used.
    pub fn headers(&self) -> &[(String, String)] {
        &self.headers
    }
    /// Whether ZATCA takes an OTP with this request, which it does only once.
    pub(crate) fn has_otp(&self) -> bool {
        let is_otp = |(name, _): &(String, String)| name.eq_ignore_ascii_case("OTP");
        self.headers.iter().any(is_otp)
    }
    /// Returns the request body (JSON) bytes.
    pub fn body(&self) -> &[u8] {
        &self.body
    }

    pub(super) fn new(method: &'static str, url: String, endpoint: String) -> Self {
        Self {
            method,
            url,
            endpoint,
            headers: vec![],
            body: vec![],
            error: None,
        }
    }
    pub(super) fn header(mut self, name: &str, value: &str) -> Self {
        if let Err(error) = http::HeaderValue::from_str(value) {
            self.error = Some(error.to_string());
        }
        self.headers.push((name.to_owned(), value.to_owned()));
        self
    }
    pub(super) fn basic_auth(self, token: String, secret: Option<String>) -> Self {
        let encoded =
            Base64::encode_string(format!("{token}:{}", secret.unwrap_or_default()).as_bytes());
        self.header("Authorization", &format!("Basic {encoded}"))
    }
    pub(super) fn json(mut self, payload: &serde_json::Value) -> Self {
        match serde_json::to_vec(payload) {
            Ok(body) => self.body = body,
            Err(error) => self.error = Some(error.to_string()),
        }
        self
    }
    pub(super) fn json_text(mut self, json: String) -> Self {
        self.body = json.into_bytes();
        self
    }
    pub(super) fn finish(self) -> Result<Self, ZatcaError> {
        if let Some(error) = &self.error {
            return Err(ZatcaError::Http(error.clone()));
        }
        Ok(self)
    }
}

/// Lets [`ZatcaClient::send`] take a prepared request as it is.
macro_rules! as_http_request {
    ($($request:ty),*) => {$(
        impl AsRef<HttpRequest> for $request {
            fn as_ref(&self) -> &HttpRequest {
                self.request()
            }
        }
    )*};
}
as_http_request!(
    InvoiceRequest,
    ComplianceRequest,
    ProductionRequest,
    RenewalRequest
);

impl AsRef<HttpRequest> for HttpRequest {
    fn as_ref(&self) -> &HttpRequest {
        self
    }
}

/// A reporting, clearance, or compliance request with its decoding context.
#[derive(Debug, Clone)]
pub struct InvoiceRequest {
    request: HttpRequest,
    operation: InvoiceOperation,
}
impl InvoiceRequest {
    pub(super) fn new(request: HttpRequest, operation: InvoiceOperation) -> Self {
        Self { request, operation }
    }
    /// Returns the HTTP request to send.
    pub fn request(&self) -> &HttpRequest {
        &self.request
    }
    /// Returns the operation of this request. Store it with the response to decode
    /// that later with [`ValidationResponse::decode_response`].
    pub fn operation(&self) -> InvoiceOperation {
        self.operation
    }
    /// Decodes a response from [`ZatcaClient::send`].
    ///
    /// To decode a stored response without the request, use
    /// [`ValidationResponse::decode_response`], which this calls.
    ///
    /// # Errors
    /// The same as [`ValidationResponse::decode_response`].
    pub fn decode_response(
        &self,
        response: &HttpResponse,
    ) -> Result<ValidationResponse, ZatcaError> {
        ValidationResponse::decode_response(self.operation, response)
    }
}

/// A compliance credential request retaining the issuing environment.
#[derive(Debug, Clone)]
pub struct ComplianceRequest {
    request: HttpRequest,
    env: Environment,
}
impl ComplianceRequest {
    pub(super) fn new(request: HttpRequest, env: Environment) -> Self {
        Self { request, env }
    }
    /// Returns the HTTP request to send.
    pub fn request(&self) -> &HttpRequest {
        &self.request
    }
    /// Returns the environment of this request. Store it with the response to decode
    /// that later with [`ComplianceCsid::decode_response`].
    pub fn env(&self) -> Environment {
        self.env
    }
    /// Decodes a response from [`ZatcaClient::send`].
    ///
    /// To decode a stored response without the request, use
    /// [`ComplianceCsid::decode_response`], which this calls.
    ///
    /// # Errors
    /// The same as [`ComplianceCsid::decode_response`].
    pub fn decode_response(&self, response: &HttpResponse) -> Result<ComplianceCsid, ZatcaError> {
        ComplianceCsid::decode_response(self.env, response)
    }
}

/// A production credential request retaining the issuing environment.
#[derive(Debug, Clone)]
pub struct ProductionRequest {
    request: HttpRequest,
    env: Environment,
}
impl ProductionRequest {
    pub(super) fn new(request: HttpRequest, env: Environment) -> Self {
        Self { request, env }
    }
    /// Returns the HTTP request to send.
    pub fn request(&self) -> &HttpRequest {
        &self.request
    }
    /// Returns the environment of this request. Store it with the response to decode
    /// that later with [`ProductionCsid::decode_response`].
    pub fn env(&self) -> Environment {
        self.env
    }
    /// Decodes a response from [`ZatcaClient::send`].
    ///
    /// To decode a stored response without the request, use
    /// [`ProductionCsid::decode_response`], which this calls.
    ///
    /// # Errors
    /// The same as [`ProductionCsid::decode_response`].
    pub fn decode_response(&self, response: &HttpResponse) -> Result<ProductionCsid, ZatcaError> {
        ProductionCsid::decode_response(self.env, response)
    }
}

/// A production credential renewal request retaining the issuing environment.
#[derive(Debug, Clone)]
pub struct RenewalRequest {
    request: HttpRequest,
    env: Environment,
}
impl RenewalRequest {
    pub(super) fn new(request: HttpRequest, env: Environment) -> Self {
        Self { request, env }
    }
    /// Returns the HTTP request to send.
    pub fn request(&self) -> &HttpRequest {
        &self.request
    }
    /// Returns the environment of this request. Store it with the response to decode
    /// that later with [`RenewalOutcome::decode_response`].
    pub fn env(&self) -> Environment {
        self.env
    }
    /// Decodes a response from [`ZatcaClient::send`].
    ///
    /// To decode a stored response without the request, use
    /// [`RenewalOutcome::decode_response`], which this calls.
    ///
    /// # Errors
    /// The same as [`RenewalOutcome::decode_response`].
    pub fn decode_response(&self, response: &HttpResponse) -> Result<RenewalOutcome, ZatcaError> {
        RenewalOutcome::decode_response(self.env, response)
    }
}

// COMPAT(1.0): callers of 0.8 use `decode` of a prepared request; remove this macro and its use.
macro_rules! decode_status_and_body {
    ($($request:ty => $output:ty),*) => {$(
        impl $request {
            /// Decodes a response from its status and its whole body.
            ///
            /// # Errors
            /// The same as `decode_response` with a complete body, and without the time to wait.
            #[deprecated(
                since = "0.9.0",
                note = "use `decode_response` with an `HttpResponse`: a status and a body do not say if a part is missing, or how long to wait"
            )]
            pub fn decode(&self, status: u16, body: &[u8]) -> Result<$output, ZatcaError> {
                self.decode_response(&HttpResponse::new(status, [], body))
            }
        }
    )*};
}
decode_status_and_body!(
    InvoiceRequest => ValidationResponse,
    ComplianceRequest => ComplianceCsid,
    ProductionRequest => ProductionCsid,
    RenewalRequest => RenewalOutcome
);

impl CsidCredentials<Compliance> {
    /// Decodes the response to a compliance credential request, for example one stored
    /// before a restart.
    ///
    /// `env` is the environment the request went to. The response does not say it, so store it
    /// with the [response](HttpResponse). The body has the token and secret: protect it like
    /// the credentials.
    ///
    /// An error status is read from the status alone if the body is not
    /// [complete](HttpResponse::is_complete).
    ///
    /// # Errors
    /// - [`ZatcaError::Unauthorized`] for HTTP 401.
    /// - [`ZatcaError::ServerError`] for HTTP 5xx.
    /// - [`ZatcaError::Response`] for any other status that is not 2xx.
    /// - [`ZatcaError::ResponseEncoding`] or [`ZatcaError::ResponseDecode`] if the body
    ///   is not a valid CSID response.
    /// - [`ZatcaError::CredentialsResponseLost`] if the body of a successful response is not
    ///   complete.
    /// - [`ZatcaError::InvalidResponse`] if the status is not a valid HTTP status code.
    ///
    /// # Examples
    /// ```rust
    /// use fatoora_core::api::{ComplianceCsid, HttpResponse, ZatcaError};
    /// use fatoora_core::config::Environment;
    ///
    /// // Loaded from your database. The connection broke before the end of the body.
    /// let (env, status, body, is_complete) = (Environment::Simulation, 200, "{", false);
    ///
    /// let mut response = HttpResponse::new(status, [], body);
    /// if !is_complete {
    ///     response = response.interrupted("the stored body is incomplete");
    /// }
    /// let error = ComplianceCsid::decode_response(env, &response).unwrap_err();
    /// assert!(matches!(error, ZatcaError::CredentialsResponseLost { http_status: Some(200), .. }));
    /// ```
    pub fn decode_response(env: Environment, response: &HttpResponse) -> Result<Self, ZatcaError> {
        let decoded = response.decode_with(|status| !is_success(status), decode_issuance);
        let (_, credentials) = decoded.map_err(ZatcaError::of_otp_request)?;
        Ok(credentials.for_environment(env))
    }
}

impl CsidCredentials<Production> {
    /// Decodes the response to a first production credential request, for example one
    /// stored before a restart.
    ///
    /// Decode the response to a renewal with [`RenewalOutcome::decode_response`]
    /// instead: it is not always production credentials.
    ///
    /// `env` is the environment the request went to. The response does not say it, so store it
    /// with the [response](HttpResponse). The body has the token and secret: protect it like
    /// the credentials.
    ///
    /// An error status is read from the status alone if the body is not
    /// [complete](HttpResponse::is_complete).
    ///
    /// # Errors
    /// - [`ZatcaError::Unauthorized`] for HTTP 401.
    /// - [`ZatcaError::ServerError`] for HTTP 5xx.
    /// - [`ZatcaError::Response`] for any other status that is not 2xx.
    /// - [`ZatcaError::ResponseEncoding`] or [`ZatcaError::ResponseDecode`] if the body
    ///   is not a valid CSID response or says `NOT_COMPLIANT`.
    /// - [`ZatcaError::ResponseRead`] or [`ZatcaError::ResponseTooLarge`] if the body of a
    ///   successful response is not complete.
    /// - [`ZatcaError::InvalidResponse`] if the status is not a valid HTTP status code.
    pub fn decode_response(env: Environment, response: &HttpResponse) -> Result<Self, ZatcaError> {
        let (json, credentials) =
            response.decode_with(|status| !is_success(status), decode_issuance)?;
        if text(&json, DISPOSITION) == Some("NOT_COMPLIANT") {
            let problem = RenewalResponseProblem::UnexpectedDisposition;
            return Err(undecodable(response.status(), problem.to_string()));
        }
        Ok(credentials.for_environment(env))
    }
}

impl RenewalOutcome {
    /// Decodes the response to a renewal, for example one stored before a restart.
    ///
    /// `env` is the environment the request went to. The response does not say it, so store it
    /// with the [response](HttpResponse). The body has the token and secret: protect it like
    /// the credentials.
    ///
    /// An error status is read from the status alone if the body is not
    /// [complete](HttpResponse::is_complete).
    ///
    /// The status and `dispositionMessage` must agree. HTTP 428 with
    /// `NOT_COMPLIANT` is [`RenewalOutcome::ComplianceRequired`], and HTTP 200
    /// with `ISSUED` is [`RenewalOutcome::Renewed`]. The fields can be at the top
    /// level or in a `value` object.
    ///
    /// # Errors
    /// - [`ZatcaError::Unauthorized`] for HTTP 401.
    /// - [`ZatcaError::ServerError`] for HTTP 5xx.
    /// - [`ZatcaError::Response`] for any other status that is not 2xx or 428.
    /// - [`ZatcaError::ResponseEncoding`] if the body is not text.
    /// - [`ZatcaError::RenewalResponse`] for any other 2xx or 428 response,
    ///   including one without a request ID, token or secret.
    /// - [`ZatcaError::CredentialsResponseLost`] if the body of a successful response or of an
    ///   HTTP 428 is not complete.
    /// - [`ZatcaError::InvalidResponse`] if the status is not a valid HTTP status code.
    pub fn decode_response(env: Environment, response: &HttpResponse) -> Result<Self, ZatcaError> {
        let has_credentials = |status| is_success(status) || status == 428;
        let decoded = response.decode_with(
            |status| !has_credentials(status),
            |status, body| {
                check_status(status)?;
                if !has_credentials(status) {
                    return Err(credential_error(status, body));
                }
                let body = credential_text(status, body)?;
                Self::decode_credentials(env, status, body).map_err(|problem| {
                    ZatcaError::RenewalResponse {
                        http_status: status,
                        problem,
                    }
                })
            },
        );
        decoded.map_err(ZatcaError::of_otp_request)
    }

    fn decode_credentials(
        env: Environment,
        status: u16,
        body: &str,
    ) -> Result<Self, RenewalResponseProblem> {
        use RenewalResponseProblem::{InvalidField, MalformedBody, UnexpectedDisposition};
        let body: Value = serde_json::from_str(body).map_err(|_| MalformedBody)?;
        let payload = match body.get("value") {
            None | Some(Value::Null) => &body,
            // Credentials in both places could disagree.
            Some(_) if body.get(TOKEN).is_some() || body.get(SECRET).is_some() => {
                return Err(MalformedBody);
            }
            Some(value) => value,
        };
        let compliance_required = match (status, text(payload, DISPOSITION)) {
            (_, None) => return Err(InvalidField(DISPOSITION)),
            (428, Some("NOT_COMPLIANT")) => true,
            (200, Some("ISSUED")) => false,
            _ => return Err(UnexpectedDisposition),
        };
        let credentials = CsidPayload::read(payload).map_err(InvalidField)?;
        // ZATCA uses a negative ID for a request it refused.
        match &credentials.request_id {
            Some(id) if !id.trim().is_empty() && !id.starts_with('-') => {}
            _ => return Err(InvalidField(REQUEST_ID)),
        }
        Ok(if compliance_required {
            Self::ComplianceRequired(credentials.for_environment(env))
        } else {
            Self::Renewed(credentials.for_environment(env))
        })
    }
}

/// Why a renewal response does not establish which credentials it has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RenewalResponseProblem {
    /// The body is empty, not JSON, or has credentials in two places.
    MalformedBody,
    /// This response field is missing, empty or has the wrong type.
    InvalidField(&'static str),
    /// The HTTP status and `dispositionMessage` contradict each other, or one of
    /// them is not known.
    UnexpectedDisposition,
}

impl std::fmt::Display for RenewalResponseProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MalformedBody => f.write_str("the body is malformed"),
            Self::InvalidField(field) => write!(f, "`{field}` is missing or invalid"),
            Self::UnexpectedDisposition => {
                write!(f, "the status and `{DISPOSITION}` do not match")
            }
        }
    }
}

impl std::error::Error for RenewalResponseProblem {}

const REQUEST_ID: &str = "requestID";
const TOKEN: &str = "binarySecurityToken";
const SECRET: &str = "secret";
const DISPOSITION: &str = "dispositionMessage";

/// A nonblank text field.
fn text<'a>(object: &'a Value, field: &str) -> Option<&'a str> {
    object
        .get(field)?
        .as_str()
        .filter(|text| !text.trim().is_empty())
}

/// The credential fields of a CSID response, before it is known which kind they are.
struct CsidPayload {
    request_id: Option<String>,
    binary_security_token: String,
    secret: String,
}

impl CsidPayload {
    /// Fails with the name of the field that is missing or invalid.
    fn read(object: &Value) -> Result<Self, &'static str> {
        let request_id = match object.get(REQUEST_ID) {
            Some(Value::Null) => None,
            Some(Value::String(id)) => Some(id.clone()),
            Some(Value::Number(id)) => Some(id.to_string()),
            _ => return Err(REQUEST_ID),
        };
        Ok(Self {
            request_id,
            binary_security_token: text(object, TOKEN).ok_or(TOKEN)?.into(),
            secret: text(object, SECRET).ok_or(SECRET)?.into(),
        })
    }

    fn for_environment<T>(self, env: Environment) -> CsidCredentials<T> {
        CsidCredentials::new(
            env,
            self.request_id,
            self.binary_security_token,
            self.secret,
        )
    }
}

pub(super) fn check_status(status: u16) -> Result<http::StatusCode, ZatcaError> {
    http::StatusCode::from_u16(status).map_err(|e| ZatcaError::InvalidResponse(e.to_string()))
}

pub(super) fn is_success(status: u16) -> bool {
    (200..300).contains(&status)
}

/// The error for a status with which ZATCA returns no credentials.
fn credential_error(status: u16, body: &[u8]) -> ZatcaError {
    let body = match status {
        // This one has the credentials of a renewal.
        428 => REDACTED.into(),
        _ => redacted_text(&String::from_utf8_lossy(body)),
    };
    match status {
        401 => ZatcaError::Unauthorized(serde_json::from_str(&body).unwrap_or_else(|_| {
            UnauthorizedResponse {
                timestamp: None,
                status: Some(status),
                error: Some("Unauthorized".into()),
                message: Some(body),
            }
        })),
        500..=599 => {
            let parsed = serde_json::from_str(&body).unwrap_or_else(|_| ServerErrorResponse {
                http_status: None,
                retry_after: None,
                had_otp: false,
                category: None,
                code: Some("ServerError".into()),
                message: Some(body),
            });
            ZatcaError::ServerError(ServerErrorResponse {
                http_status: Some(status),
                ..parsed
            })
        }
        _ => ZatcaError::Response(Box::new(HttpResponseError::new(status, body))),
    }
}

/// The body of a response that should have credentials. They are never repaired: a wrong
/// byte is an error. An error about such a response never has its body, because a secret
/// in an unexpected place looks like any other text.
fn credential_text(status: u16, body: &[u8]) -> Result<&str, ZatcaError> {
    std::str::from_utf8(body).map_err(|_| {
        ZatcaError::ResponseEncoding(Box::new(HttpResponseError::new(status, REDACTED.into())))
    })
}

fn undecodable(status: u16, message: String) -> ZatcaError {
    ZatcaError::ResponseDecode {
        response: Box::new(HttpResponseError::new(status, REDACTED.into())),
        message,
    }
}

/// Decodes a first compliance or production credential, which only a 2xx has.
fn decode_issuance(status: u16, body: &[u8]) -> Result<(Value, CsidPayload), ZatcaError> {
    check_status(status)?;
    if !is_success(status) {
        return Err(credential_error(status, body));
    }
    let json: Value = serde_json::from_str(credential_text(status, body)?)
        .map_err(|e| undecodable(status, e.to_string()))?;
    let payload = CsidPayload::read(&json).map_err(|field| {
        let problem = RenewalResponseProblem::InvalidField(field);
        undecodable(status, problem.to_string())
    })?;
    Ok((json, payload))
}

const CREDENTIAL_FIELDS: &[&str] = &[TOKEN, SECRET];
/// The invoice that ZATCA returns, and the one of the request if a gateway repeats it.
const INVOICE_FIELDS: &[&str] = &["clearedInvoice", "invoice"];

/// A response body for an error or a log, without the credentials or invoice it may have.
pub(crate) fn redacted_text(body: &str) -> String {
    let shown = match serde_json::from_str::<Value>(body) {
        Ok(mut json) => redact(&mut json).then(|| json.to_string()),
        Err(_) => is_sensitive(body).then(|| REDACTED.into()),
    };
    shown.unwrap_or_else(|| body.to_owned())
}

/// Replaces credentials and invoices, and returns whether there were any. Looks into JSON
/// inside a string too, which is how some gateways wrap an answer.
pub(crate) fn redact(value: &mut Value) -> bool {
    let mut found = false;
    match value {
        Value::Object(fields) => {
            for (name, value) in fields {
                let name = name.as_str();
                if !CREDENTIAL_FIELDS.contains(&name) && !INVOICE_FIELDS.contains(&name) {
                    found |= redact(value);
                } else if !value.is_null() {
                    *value = REDACTED.into();
                    found = true;
                }
            }
        }
        Value::Array(items) => {
            for item in items {
                found |= redact(item);
            }
        }
        Value::String(text) => {
            let shown = redacted_text(text);
            found = shown != *text;
            *text = shown;
        }
        _ => {}
    }
    found
}

/// Whether text that is not JSON can have credentials or an invoice.
fn is_sensitive(text: &str) -> bool {
    // A credential has no form of its own, so anything like a value after its name counts.
    // A message such as "wrong secret" stays.
    let has_credential = |name: &&str| {
        let mut after = text.split(*name).skip(1);
        after.any(|rest| rest.contains([':', '=', '>', '&']))
    };
    let is_invoice_tag = |tag: &str| {
        let name = tag.split(|c: char| !c.is_alphanumeric() && c != ':').next();
        name.and_then(|name| name.rsplit(':').next()) == Some("Invoice")
    };
    CREDENTIAL_FIELDS.iter().any(has_credential)
        || INVOICE_FIELDS
            .iter()
            .any(|name| text.contains(&format!("\"{name}\"")))
        || text
            .split('<')
            .skip(1)
            .chain(text.split("&lt;").skip(1))
            .any(is_invoice_tag)
        || text
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '+' && c != '/')
            .any(is_encoded_document)
}

/// Whether a word is the Base64 of XML, of a certificate as in a token, or of a token and its
/// secret as in the `Authorization` header, which a gateway can repeat.
fn is_encoded_document(word: &str) -> bool {
    const START: usize = 12;
    let Some(Ok(start)) = word.get(..START).map(Base64::decode_vec) else {
        return false;
    };
    let start = start.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&start);
    let is_text = start
        .iter()
        .all(|byte| byte.is_ascii_graphic() || byte.is_ascii_whitespace());
    // `TUlJ` is the Base64 of `MII`, so the start of a token.
    let is_credential = start.starts_with(b"MII") || start.starts_with(b"TUlJ");
    is_text && (is_credential || start.trim_ascii_start().starts_with(b"<"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::invoice::{InvoiceSubType, InvoiceType};

    #[test]
    fn prepared_invoice_owns_inputs_and_keeps_operation_context() {
        let client = ZatcaClient::new(Config::default()).unwrap();
        let invoice =
            super::super::tests::build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Simplified));
        let credentials =
            CsidCredentials::<Production>::new(Environment::NonProduction, None, "token", "secret");
        let prepared = client
            .prepare_report_simplified_invoice(&invoice, &credentials, Some("ar"))
            .unwrap();
        let expected = serde_json::json!({"invoiceHash": invoice.invoice_hash(), "uuid": invoice.uuid(), "invoice": invoice.to_xml_base64()});
        drop(invoice);
        drop(credentials);
        drop(client);
        assert_eq!(prepared.request().method(), "POST");
        assert!(
            prepared
                .request()
                .url()
                .ends_with("/invoices/reporting/single")
        );
        let headers = prepared.request().headers();
        for (name, value) in [
            ("Accept-Version", "V2"),
            ("Clearance-Status", "0"),
            ("accept-language", "ar"),
            ("Authorization", "Basic dG9rZW46c2VjcmV0"),
        ] {
            assert!(headers.contains(&(name.into(), value.into())));
        }
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(prepared.request().body()).unwrap(),
            expected
        );
        let body = br#"{"validationResults":{"status":"PASS"},"reportingStatus":"NOT_REPORTED","clearanceStatus":"CLEARED"}"#;
        let response = prepared
            .decode_response(&HttpResponse::new(200, [], body))
            .unwrap();
        assert_eq!(response.outcome(), InvoiceOutcome::Rejected);
        assert!(response.ensure_accepted().is_err());
        let duplicate = prepared
            .decode_response(&HttpResponse::new(409, [], body))
            .unwrap();
        assert_eq!(duplicate.http_status(), Some(409));
        assert_eq!(duplicate.outcome(), InvoiceOutcome::Duplicate);
        assert_eq!(
            prepared
                .decode_response(&HttpResponse::new(422, [], body))
                .unwrap_err()
                .http_status(),
            Some(422)
        );
        assert!(matches!(
            prepared.decode_response(&HttpResponse::new(200, [], b"bad")),
            Err(ZatcaError::ResponseDecode { .. })
        ));
        assert!(
            prepared
                .decode_response(&HttpResponse::new(0, [], body))
                .is_err()
        );
        assert_eq!(prepared.operation(), InvoiceOperation::Reporting);
        assert!(!format!("{prepared:?}").contains("dG9r"));
    }

    #[test]
    fn prepared_request_debug_omits_credentials_and_authorization_header() {
        const TOKEN: &str = "TUlJQ1BUQ0NBZU9nQXdJQkFnSTOKEN";
        const SECRET: &str = "Dehvg1fc8GF6Jwt5bOxXwC6enSECRET";
        let client = ZatcaClient::new(Config::default()).unwrap();
        let invoice =
            super::super::tests::build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Simplified));
        let credentials =
            CsidCredentials::<Production>::new(Environment::NonProduction, None, TOKEN, SECRET);
        let invoice_request = client
            .prepare_report_simplified_invoice(&invoice, &credentials, None)
            .unwrap();
        let (_, authorization) = invoice_request
            .request()
            .headers()
            .iter()
            .find(|(name, _)| name == "Authorization")
            .expect("authorization header")
            .clone();
        let encoded = authorization.trim_start_matches("Basic ").to_owned();
        let http = invoice_request.request().clone();
        let compliance = ComplianceRequest::new(http.clone(), Environment::Simulation);
        let production = ProductionRequest::new(http.clone(), Environment::Simulation);
        let renewal = RenewalRequest::new(http.clone(), Environment::Simulation);
        let rendered = [
            format!("{http:?}"),
            format!("{http:#?}"),
            format!("{invoice_request:?}"),
            format!("{invoice_request:#?}"),
            format!("{compliance:?}"),
            format!("{compliance:#?}"),
            format!("{production:?}"),
            format!("{production:#?}"),
            format!("{renewal:?}"),
            format!("{renewal:#?}"),
        ];
        for rendered in rendered {
            for needle in [TOKEN, SECRET, authorization.as_str(), encoded.as_str()] {
                assert!(!rendered.contains(needle), "leaked {needle}: {rendered}");
            }
            assert!(!rendered.contains("Authorization"), "{rendered}");
        }
        assert_eq!(compliance.env(), Environment::Simulation);
        assert_eq!(production.env(), Environment::Simulation);
        assert_eq!(renewal.env(), Environment::Simulation);
    }

    #[test]
    fn preparation_rejects_mismatched_scope_and_invalid_headers() {
        let client = ZatcaClient::new(Config::default()).unwrap();
        let invoice =
            super::super::tests::build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Standard));
        let credentials =
            CsidCredentials::<Production>::new(Environment::NonProduction, None, "token", "secret");
        assert!(
            client
                .prepare_report_simplified_invoice(&invoice, &credentials, None)
                .is_err()
        );
        let credentials =
            CsidCredentials::<Production>::new(Environment::Production, None, "token", "secret");
        assert!(
            client
                .prepare_clear_standard_invoice(&invoice, &credentials, None)
                .is_err()
        );
        assert!(
            HttpRequest::new("POST", "https://example.test/".into(), String::new())
                .header("OTP", "x\r\nInjected: yes")
                .finish()
                .is_err()
        );
    }

    /// The headers of each call, as the clients before 0.9 sent them with the right mode.
    #[test]
    fn each_call_sends_its_own_clearance_status() {
        let client = ZatcaClient::builder(Environment::NonProduction);
        let sandbox = client.clone().disable_sandbox_clearance().build().unwrap();
        let client = client.build().unwrap();
        let simplified =
            super::super::tests::build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Simplified));
        let standard =
            super::super::tests::build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Standard));
        let credentials =
            CsidCredentials::<Production>::new(Environment::NonProduction, None, "token", "secret");
        const REPORTING: &str = "invoices/reporting/single";
        for (client, cleared) in [(&client, "1"), (&sandbox, "0")] {
            for (prepared, invoice, path, status) in [
                (
                    client.prepare_report_simplified_invoice(&simplified, &credentials, None),
                    &simplified,
                    REPORTING,
                    "0",
                ),
                (
                    client.prepare_clear_standard_invoice(&standard, &credentials, None),
                    &standard,
                    "invoices/clearance/single",
                    cleared,
                ),
                (
                    client.prepare_report_standard_invoice(&standard, &credentials, None),
                    &standard,
                    REPORTING,
                    "0",
                ),
            ] {
                let prepared = prepared.unwrap();
                let request = prepared.request();
                assert_eq!(request.method(), "POST");
                assert_eq!(request.url(), format!("{}{path}", client.endpoint()));
                let headers: Vec<_> = request
                    .headers()
                    .iter()
                    .map(|(name, value)| (name.as_str(), value.as_str()))
                    .collect();
                assert_eq!(
                    headers,
                    [
                        ("Accept", "application/json"),
                        ("Accept-Version", "V2"),
                        ("Content-Type", "application/json"),
                        ("Clearance-Status", status),
                        ("Authorization", "Basic dG9rZW46c2VjcmV0"),
                        ("accept-language", "en"),
                    ],
                    "{path}"
                );
                assert_eq!(request.body(), invoice.to_submission_json().as_bytes());
            }
        }
    }

    #[test]
    fn credential_decoding_retains_environment_and_renewal_contract() {
        let request = HttpRequest::new("PATCH", "https://example.test/".into(), String::new());
        let renewal = RenewalRequest::new(request.clone(), Environment::Simulation);
        let body =
            br#"{"value":{"requestID":123,"dispositionMessage":"NOT_COMPLIANT","binarySecurityToken":"token","secret":"secret"}}"#;
        assert_eq!(
            renewal
                .decode_response(&HttpResponse::new(428, [], body))
                .unwrap(),
            RenewalOutcome::ComplianceRequired(CsidCredentials::new(
                Environment::Simulation,
                Some("123".into()),
                "token",
                "secret",
            ))
        );
        assert!(matches!(
            renewal.decode_response(&HttpResponse::new(401, [], b"bad")),
            Err(ZatcaError::Unauthorized(_))
        ));
        assert!(matches!(
            renewal.decode_response(&HttpResponse::new(500, [], b"bad")),
            Err(ZatcaError::ServerError(_))
        ));
        let issuance = ProductionRequest::new(request, Environment::Simulation);
        assert!(
            issuance
                .decode_response(&HttpResponse::new(428, [], body))
                .is_err()
        );
        // Throttling and outages are transient, except after a renewal, which has an OTP.
        let slow = br#"{"message":"slow down"}"#;
        for (transient, throttled, outage) in [
            (
                false,
                renewal
                    .decode_response(&HttpResponse::new(429, [], slow))
                    .unwrap_err(),
                renewal
                    .decode_response(&HttpResponse::new(503, [], b"down"))
                    .unwrap_err(),
            ),
            (
                true,
                issuance
                    .decode_response(&HttpResponse::new(429, [], slow))
                    .unwrap_err(),
                issuance
                    .decode_response(&HttpResponse::new(503, [], b"down"))
                    .unwrap_err(),
            ),
        ] {
            assert_eq!(throttled.http_status(), Some(429));
            assert_eq!(throttled.is_transient(), transient);
            assert!(matches!(outage, ZatcaError::ServerError(_)), "{outage:?}");
            assert_eq!(outage.is_transient(), transient);
        }
        let rejected = issuance
            .decode_response(&HttpResponse::new(400, [], b"bad"))
            .unwrap_err();
        assert!(matches!(rejected, ZatcaError::Response(_)));
        assert_eq!(rejected.http_status(), Some(400));
        assert!(!rejected.is_transient());
    }

    const TOKEN_VALUE: &str = "provisional-token";
    const SECRET_VALUE: &str = "provisional-key";

    fn renewal_request() -> RenewalRequest {
        let request = HttpRequest::new("PATCH", "https://example.test/".into(), String::new());
        RenewalRequest::new(request, Environment::Simulation)
    }

    fn credentials_body(disposition: &str) -> Value {
        serde_json::json!({
            "requestID": 123,
            "tokenType": null,
            "dispositionMessage": disposition,
            "binarySecurityToken": TOKEN_VALUE,
            "secret": SECRET_VALUE,
        })
    }

    /// Checks that nothing which can reach a log or a binding has the credentials,
    /// and returns the details.
    fn assert_redacted(error: ZatcaError) -> Value {
        let texts = [error.to_string(), format!("{error:?}")];
        let details = crate::Error::from(error).details_json();
        for text in texts.iter().chain([&details]) {
            assert!(!text.contains(TOKEN_VALUE), "{text}");
            assert!(!text.contains(SECRET_VALUE), "{text}");
        }
        serde_json::from_str(&details).unwrap()
    }

    #[test]
    fn renewal_needs_a_status_and_disposition_that_agree() {
        let renewal = renewal_request();
        fn expected<T>() -> CsidCredentials<T> {
            let id = Some("123".into());
            CsidCredentials::new(Environment::Simulation, id, TOKEN_VALUE, SECRET_VALUE)
        }
        for (status, disposition, outcome) in [
            (
                428,
                "NOT_COMPLIANT",
                Some(RenewalOutcome::ComplianceRequired(expected())),
            ),
            (200, "ISSUED", Some(RenewalOutcome::Renewed(expected()))),
            (428, "ISSUED", None),
            (200, "NOT_COMPLIANT", None),
            (202, "ISSUED", None),
            (200, "PENDING", None),
            (428, "PENDING", None),
        ] {
            let direct = credentials_body(disposition);
            let wrapped = serde_json::json!({ "value": direct });
            let null_wrapper = {
                let mut body = direct.clone();
                body["value"] = Value::Null;
                body
            };
            for body in [direct, wrapped, null_wrapper] {
                let decoded = renewal.decode_response(&HttpResponse::new(
                    status,
                    [],
                    body.to_string().as_bytes(),
                ));
                if let Some(outcome) = &outcome {
                    assert_eq!(&decoded.unwrap(), outcome);
                    continue;
                }
                let error = decoded.unwrap_err();
                assert_eq!(error.http_status(), Some(status));
                assert_eq!(error.kind(), crate::ErrorKind::Parse);
                assert!(!error.is_transient());
                assert_eq!(assert_redacted(error)["reason"], "unexpected_disposition");
            }
        }
    }

    #[test]
    fn renewal_needs_every_credential_field() {
        let renewal = renewal_request();
        for (status, disposition) in [(428, "NOT_COMPLIANT"), (200, "ISSUED")] {
            for field in [REQUEST_ID, TOKEN, SECRET, DISPOSITION] {
                let mut unusable = vec![None, Some(Value::Null), Some("  ".into())];
                unusable.push(Some(serde_json::json!({"nested": SECRET_VALUE})));
                if field == REQUEST_ID {
                    unusable.push(Some((-2).into()));
                }
                for value in unusable {
                    let mut body = credentials_body(disposition);
                    match value {
                        Some(value) => body[field] = value,
                        None => drop(body.as_object_mut().unwrap().remove(field)),
                    }
                    for body in [body.clone(), serde_json::json!({ "value": body })] {
                        let error = renewal
                            .decode_response(&HttpResponse::new(
                                status,
                                [],
                                body.to_string().as_bytes(),
                            ))
                            .unwrap_err();
                        assert!(error.to_string().contains(field), "{field}: {error}");
                        let details = assert_redacted(error);
                        assert_eq!(details["type"], "api_renewal_response");
                        assert_eq!(details["http_status"], status);
                        assert_eq!(details["reason"], "invalid_field");
                        assert_eq!(details["field"], field);
                    }
                }
            }
        }
    }

    #[test]
    fn renewal_rejects_malformed_and_conflicting_bodies() {
        let renewal = renewal_request();
        let full = credentials_body("NOT_COMPLIANT");
        let mut twice = full.clone();
        twice["value"] = credentials_body("ISSUED");
        let full = full.to_string();
        let cut_off = &full[..full.len() - 2];
        for body in ["", "not json", cut_off, &twice.to_string()] {
            for status in [200, 428] {
                let error = renewal
                    .decode_response(&HttpResponse::new(status, [], body.as_bytes()))
                    .unwrap_err();
                assert_eq!(
                    error.to_string(),
                    format!(
                        "Renewal response (HTTP {status}) is not usable: the body is malformed"
                    )
                );
                assert_eq!(assert_redacted(error)["reason"], "malformed_body");
            }
        }
        for body in ["null", "[]", "1"] {
            let error = renewal
                .decode_response(&HttpResponse::new(428, [], body.as_bytes()))
                .unwrap_err();
            let problem = std::error::Error::source(&error)
                .and_then(|source| source.downcast_ref::<RenewalResponseProblem>());
            assert_eq!(
                problem,
                Some(&RenewalResponseProblem::InvalidField(DISPOSITION))
            );
            assert!(
                error
                    .to_string()
                    .ends_with("`dispositionMessage` is missing or invalid")
            );
        }
    }

    #[test]
    fn first_issuance_rejects_provisional_responses_without_leaking_them() {
        let request = HttpRequest::new("POST", "https://example.test/".into(), String::new());
        let production = ProductionRequest::new(request.clone(), Environment::Simulation);
        let compliance = ComplianceRequest::new(request, Environment::Simulation);
        let provisional = credentials_body("NOT_COMPLIANT").to_string();
        let wrapped = format!("{{\"value\":{provisional}}}");
        let listed = format!("[{provisional},{provisional}]");
        let cut_off = &provisional[..provisional.len() - 2];
        for body in [provisional.as_str(), &wrapped, &listed, cut_off] {
            for status in [400, 428, 429, 500] {
                assert_redacted(
                    production
                        .decode_response(&HttpResponse::new(status, [], body.as_bytes()))
                        .unwrap_err(),
                );
                assert_redacted(
                    compliance
                        .decode_response(&HttpResponse::new(status, [], body.as_bytes()))
                        .unwrap_err(),
                );
                assert_redacted(
                    renewal_request()
                        .decode_response(&HttpResponse::new(500, [], body.as_bytes()))
                        .unwrap_err(),
                );
                assert_redacted(
                    renewal_request()
                        .decode_response(&HttpResponse::new(401, [], body.as_bytes()))
                        .unwrap_err(),
                );
            }
        }
        assert!(matches!(
            production.decode_response(&HttpResponse::new(428, [], provisional.as_bytes())),
            Err(ZatcaError::Response(_))
        ));
        // A success status does not make them production credentials either.
        assert_redacted(
            production
                .decode_response(&HttpResponse::new(200, [], provisional.as_bytes()))
                .unwrap_err(),
        );
        // A value of the wrong type stays out of the error too.
        let mut mistyped = credentials_body("ISSUED");
        mistyped[SECRET] = serde_json::json!([SECRET_VALUE]);
        let error = production
            .decode_response(&HttpResponse::new(200, [], mistyped.to_string().as_bytes()))
            .unwrap_err();
        assert!(error.to_string().contains("`secret`"), "{error}");
        assert_redacted(error);
    }

    #[test]
    fn recorded_renewal_responses_decode() {
        let recorded: Value =
            serde_json::from_str(include_str!("../../tests/fixtures/renewal/responses.json"))
                .unwrap();
        let decode = |source: &str, name: &str| {
            let case = &recorded[source][name];
            let status = case["status"].as_u64().unwrap() as u16;
            let body = match &case["body"] {
                Value::String(text) => text.clone(),
                json => json.to_string(),
            };
            renewal_request().decode_response(&HttpResponse::new(status, [], body.as_bytes()))
        };
        let renewed = decode("sandbox", "renewed").unwrap();
        assert!(matches!(renewed, RenewalOutcome::Renewed(_)));
        let required = decode("reported", "compliance_required").unwrap();
        let expected = CsidCredentials::new(
            Environment::Simulation,
            Some("1234567890123".into()),
            REDACTED,
            REDACTED,
        );
        assert_eq!(required, RenewalOutcome::ComplianceRequired(expected));
        assert!(matches!(
            decode("sandbox", "bad_auth"),
            Err(ZatcaError::Unauthorized(_))
        ));
        // ZATCA's reason for a refusal is kept.
        for (source, name, reason) in [
            ("sandbox", "no_otp", "Missing-OTP"),
            ("sandbox", "wrong_otp", "Invalid-OTP"),
            ("sandbox", "bad_csr", "Invalid Request"),
            ("reported", "refused", "sign the csr"),
        ] {
            let error = decode(source, name).unwrap_err();
            assert_eq!(error.kind(), crate::ErrorKind::Api);
            let details = crate::Error::from(error).details_json();
            assert!(details.contains(reason), "{details}");
        }
    }
}
