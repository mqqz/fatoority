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
#[path = "prepared_tests.rs"]
mod tests;
