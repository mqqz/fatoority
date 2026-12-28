//! The HTTP response to a request, before it is decoded.
use super::ZatcaError;
use std::time::Duration;

/// An HTTP response as it arrived, from [`ZatcaClient::send`](super::ZatcaClient::send).
///
/// Store the [status](Self::status), the [body](Self::body), whether it is
/// [complete](Self::is_complete), the [limit that it exceeded](Self::exceeded_limit) and the
/// time to [wait](Self::retry_after) before you decode the response. With the operation of
/// the request, they give the same result again later: see
/// [`ValidationResponse::decode_response`](super::ValidationResponse::decode_response).
/// For credentials, store the environment instead of the operation, and which credentials you
/// asked for: [`ComplianceCsid`](super::ComplianceCsid::decode_response),
/// [`ProductionCsid`](super::ProductionCsid::decode_response) and
/// [`RenewalOutcome`](super::RenewalOutcome::decode_response) can read the same body.
///
/// The body of a response with credentials has the token and secret, and the body of a
/// clearance has the invoice. `Debug` shows neither the body nor the headers.
///
/// # Examples
/// ```rust
/// use fatoora_core::api::{InvoiceRequest, ValidationResponse, ZatcaClient, ZatcaError};
/// # fn store(_: fatoora_core::api::InvoiceOperation, _: u16, _: &[u8], _: bool) {}
///
/// async fn submit(
///     client: &ZatcaClient,
///     request: &InvoiceRequest, // from client.prepare_report_simplified_invoice(...)
/// ) -> Result<ValidationResponse, ZatcaError> {
///     let response = client.send(request).await?;
///     store(request.operation(), response.status(), response.body(), response.is_complete());
///     request.decode_response(&response)
/// }
/// ```
#[derive(Clone, PartialEq, Eq)]
pub struct HttpResponse {
    status: u16,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
    unread: Option<Unread>,
}

/// Why the rest of a body is missing.
#[derive(Clone, PartialEq, Eq)]
enum Unread {
    Interrupted(String),
    TooLarge(usize),
}

// Manual impl: the body can have credentials or an invoice, and a header a cookie.
impl std::fmt::Debug for HttpResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HttpResponse")
            .field("status", &self.status)
            .field("body_bytes", &self.body.len())
            .field("is_complete", &self.is_complete())
            .field("exceeded_limit", &self.exceeded_limit())
            .finish_non_exhaustive()
    }
}

impl HttpResponse {
    /// A response that you received yourself, for example with your own HTTP
    /// client or in a test. With its headers, an error has the time to
    /// [wait](Self::retry_after), which the shorter `decode(status, body)` of a request
    /// cannot know. If part of the body is missing, add [`interrupted`](Self::interrupted).
    ///
    /// # Examples
    /// ```rust
    /// use fatoora_core::api::{HttpResponse, InvoiceRequest, ZatcaError};
    ///
    /// fn read(request: &InvoiceRequest, status: u16, body: Vec<u8>) -> Result<(), ZatcaError> {
    ///     let headers = [("Retry-After".to_owned(), "120".to_owned())];
    ///     let response = HttpResponse::new(status, headers, body);
    ///     request.decode_response(&response)?.ensure_accepted()
    /// }
    /// ```
    pub fn new(
        status: u16,
        headers: impl IntoIterator<Item = (String, String)>,
        body: impl Into<Vec<u8>>,
    ) -> Self {
        Self {
            status,
            headers: headers.into_iter().collect(),
            body: body.into(),
            unread: None,
        }
    }

    /// For the bindings that cannot pass a list of headers.
    #[doc(hidden)]
    pub fn add_header(&mut self, name: String, value: String) {
        self.headers.push((name, value));
    }

    /// The same response with a body that broke off, for example because the connection was
    /// lost. It is not [complete](Self::is_complete) then.
    ///
    /// Use this for a response that you received or stored yourself, before you decode it with
    /// [`ValidationResponse::decode_response`](super::ValidationResponse::decode_response)
    /// or `decode_response` of the request. If the body matters, the result is
    /// [`ZatcaError::ResponseRead`] with `message`, which says why the body is missing.
    pub fn interrupted(mut self, message: impl Into<String>) -> Self {
        self.unread = Some(Unread::Interrupted(message.into()));
        self
    }

    /// The same response with a body that was not read to the end, because it has more than
    /// `limit` bytes. It is not [complete](Self::is_complete) then.
    ///
    /// Like [`interrupted`](Self::interrupted), but the result is
    /// [`ZatcaError::ResponseTooLarge`]. [`exceeded_limit`](Self::exceeded_limit) gives the
    /// limit again.
    pub fn too_large(mut self, limit: usize) -> Self {
        self.unread = Some(Unread::TooLarge(limit));
        self
    }

    /// The HTTP status code.
    pub fn status(&self) -> u16 {
        self.status
    }

    /// Every response header as a `(name, value)` pair, in the order received. The
    /// client gives the names in lower case. Bytes outside ASCII are read as Latin-1.
    pub fn headers(&self) -> &[(String, String)] {
        &self.headers
    }

    /// The first header with this name, in any case. Use it for a request ID that the
    /// gateway sends, for example.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(found, _)| found.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    /// The exact bytes of the body, or those that arrived if it is not
    /// [complete](Self::is_complete).
    pub fn body(&self) -> &[u8] {
        &self.body
    }

    /// Whether the whole body was read. It is not if the connection broke, the request
    /// timed out or the body is larger than the limit of the client.
    ///
    /// If you store an incomplete response, store that it is incomplete too, and the
    /// [limit that it exceeded](Self::exceeded_limit). It is not ZATCA's whole answer: read it
    /// later with [`too_large`](Self::too_large) or [`interrupted`](Self::interrupted), and
    /// [`ValidationResponse::decode_response`](super::ValidationResponse::decode_response).
    pub fn is_complete(&self) -> bool {
        self.unread.is_none()
    }

    /// The limit in bytes, if the body was not read to the end because it is larger than
    /// that. `None` for a complete body and for one that broke off.
    ///
    /// The two give different errors. A body that broke off is
    /// [`ZatcaError::ResponseRead`], and the same request can get the whole answer. One
    /// above the limit is [`ZatcaError::ResponseTooLarge`], and the same request gets the
    /// same error until you raise the limit. So store this with an incomplete response, and
    /// give it back with [`too_large`](Self::too_large).
    ///
    /// # Examples
    /// ```rust
    /// use fatoora_core::api::HttpResponse;
    ///
    /// let stored = HttpResponse::new(200, [], "{").too_large(16);
    /// assert_eq!((stored.is_complete(), stored.exceeded_limit()), (false, Some(16)));
    /// let cut = HttpResponse::new(200, [], "{").interrupted("the connection was lost");
    /// assert_eq!((cut.is_complete(), cut.exceeded_limit()), (false, None));
    /// ```
    pub fn exceeded_limit(&self) -> Option<usize> {
        match self.unread {
            Some(Unread::TooLarge(limit)) => Some(limit),
            _ => None,
        }
    }

    /// How long the server asks you to wait, from the `Retry-After` header: a number of
    /// seconds, or a date, which is compared with the `Date` header of the response.
    /// `None` if there is no such header or it cannot be read. Never more than [`u32::MAX`]
    /// seconds, which every binding can represent.
    pub fn retry_after(&self) -> Option<Duration> {
        let value = self.header("retry-after")?.trim();
        let longest = Duration::from_secs(u32::MAX.into());
        if !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit()) {
            return Some(
                value
                    .parse()
                    .map_or(longest, Duration::from_secs)
                    .min(longest),
            );
        }
        let date = |text: &str| chrono::DateTime::parse_from_rfc2822(text.trim()).ok();
        let wait = date(value)? - date(self.header("date")?)?;
        Some(wait.to_std().unwrap_or_default().min(longest))
    }

    /// Runs `decode` on the status and body. `status_suffices` says for which statuses an
    /// unreadable body does not matter.
    pub(super) fn decode_with<T>(
        &self,
        status_suffices: impl FnOnce(u16) -> bool,
        decode: impl FnOnce(u16, &[u8]) -> Result<T, ZatcaError>,
    ) -> Result<T, ZatcaError> {
        let http_status = self.status;
        let body = match &self.unread {
            None => self.body.as_slice(),
            Some(_) if status_suffices(http_status) => &[],
            Some(Unread::Interrupted(message)) => {
                return Err(ZatcaError::ResponseRead {
                    http_status,
                    message: message.clone(),
                });
            }
            Some(Unread::TooLarge(limit)) => {
                return Err(ZatcaError::ResponseTooLarge {
                    http_status,
                    limit: *limit,
                });
            }
        };
        decode(http_status, body).map_err(|error| error.with_retry_after(self.retry_after()))
    }
}
