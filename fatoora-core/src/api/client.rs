//! Configuration and construction of the native HTTP client.
use super::{ZatcaClient, ZatcaError};
use crate::config::{Config, Environment};
use std::time::Duration;

// COMPAT(1.0): setups of 0.8 can still set this variable, and must not send to ZATCA by surprise;
// remove it with `ClientConfigProblem::EndpointVariable` and the parameter of `build_with`.
/// Replaced the endpoint of every client until 0.8. It is never followed now.
const RETIRED_ENDPOINT_VARIABLE: &str = "FATOORA_ZATCA_BASE_URL";

/// What is wrong with the settings of a [`ZatcaClientBuilder`], in
/// [`ZatcaError::ClientConfig`]. It never has the rejected value, which could be a
/// URL with a password.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ClientConfigProblem {
    /// The timeout of a request is zero.
    InvalidTimeout,
    /// The connect timeout is zero.
    InvalidConnectTimeout,
    /// The largest response size is zero.
    InvalidMaxResponseBytes,
    /// The endpoint is not an absolute `http` or `https` URL, or it has user
    /// information, a query or a fragment.
    InvalidEndpoint,
    /// A production client was given a plain `http` endpoint on another machine, or
    /// a plain `http` endpoint together with a proxy, which would see the credentials.
    InsecureEndpoint,
    /// The proxy is not an absolute `http` or `https` URL.
    InvalidProxy,
    /// The environment variable `FATOORA_ZATCA_BASE_URL` is set. Until 0.8 it
    /// replaced the endpoint. Pass the address to
    /// [`ZatcaClientBuilder::endpoint`], or unset the variable.
    EndpointVariable,
    /// [`ZatcaClientBuilder::disable_sandbox_clearance`] was used for simulation or
    /// production, or with one of their addresses as the endpoint.
    SandboxOnly,
}

impl std::fmt::Display for ClientConfigProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::InvalidTimeout => "the timeout must be greater than zero",
            Self::InvalidConnectTimeout => "the connect timeout must be greater than zero",
            Self::InvalidMaxResponseBytes => "the largest response size must be greater than zero",
            Self::InvalidEndpoint => {
                "the endpoint must be an http or https URL without user information, query or fragment"
            }
            Self::InsecureEndpoint => {
                "a production endpoint must use https, except on this machine and without a proxy"
            }
            Self::InvalidProxy => "the proxy must be an http or https URL",
            Self::EndpointVariable => {
                "FATOORA_ZATCA_BASE_URL is set but no longer used: set the endpoint on the client, or unset the variable"
            }
            Self::SandboxOnly => "clearance can only be disabled in the sandbox",
        })
    }
}

impl std::error::Error for ClientConfigProblem {}

#[derive(Clone)]
enum ProxyChoice {
    System,
    Direct,
    Url(String),
}

/// Settings for a [`ZatcaClient`], from [`ZatcaClient::builder`].
///
/// | Setting | Default |
/// | --- | --- |
/// | [`timeout`](Self::timeout) | 60 seconds |
/// | [`connect_timeout`](Self::connect_timeout) | 10 seconds |
/// | [`max_response_bytes`](Self::max_response_bytes) | 16 MiB |
/// | [`endpoint`](Self::endpoint) | The address of the environment |
/// | [`proxy`](Self::proxy) | The proxy of the system, for `https` endpoints |
/// | [`disable_sandbox_clearance`](Self::disable_sandbox_clearance) | Clearance is enabled |
///
/// The timeouts, the response limit and the proxy apply to the requests this
/// client sends. If you send a [prepared request](super::HttpRequest) yourself,
/// they are up to your HTTP client. On `wasm32` targets, where the client never
/// sends requests, they are checked and otherwise ignored.
///
/// # Examples
/// ```rust
/// use std::time::Duration;
/// use fatoora_core::api::{ZatcaClient, ZatcaError};
/// use fatoora_core::config::Environment;
///
/// let client = ZatcaClient::builder(Environment::Production)
///     .connect_timeout(Duration::from_secs(5))
///     .timeout(Duration::from_secs(30))
///     .build()?;
/// # let _ = client;
/// # Ok::<(), ZatcaError>(())
/// ```
#[derive(Clone)]
#[must_use = "call build() to get the client"]
pub struct ZatcaClientBuilder {
    config: Config,
    timeout: Duration,
    connect_timeout: Duration,
    max_response_bytes: usize,
    endpoint: Option<String>,
    proxy: ProxyChoice,
    sandbox_clearance_disabled: bool,
}

// Manual impl: a proxy URL can contain a password.
impl std::fmt::Debug for ZatcaClientBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ZatcaClientBuilder")
            .field("config", &self.config)
            .field("timeout", &self.timeout)
            .field("connect_timeout", &self.connect_timeout)
            .field("max_response_bytes", &self.max_response_bytes)
            .field("custom_endpoint", &self.endpoint.is_some())
            .field(
                "proxy",
                &match self.proxy {
                    ProxyChoice::System => "system",
                    ProxyChoice::Direct => "none",
                    ProxyChoice::Url(_) => "custom",
                },
            )
            .field(
                "sandbox_clearance_disabled",
                &self.sandbox_clearance_disabled,
            )
            .finish()
    }
}

impl ZatcaClientBuilder {
    pub(super) fn new(config: Config) -> Self {
        Self {
            config,
            timeout: Duration::from_secs(60),
            connect_timeout: Duration::from_secs(10),
            // ZATCA accepts invoices of about 10 MB. A clearance response returns
            // one as Base64, which is at most 4/3 of that, with its messages.
            max_response_bytes: 16 * 1024 * 1024,
            endpoint: None,
            proxy: ProxyChoice::System,
            sandbox_clearance_disabled: false,
        }
    }

    /// Limits each whole request, from connecting until the response is read.
    ///
    /// After a timeout ZATCA may still have processed the request: see
    /// [`ZatcaError::is_transient`].
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Limits making a connection, with the DNS lookup and the TLS handshake. It
    /// counts towards [`timeout`](Self::timeout), so a longer value has no effect.
    pub fn connect_timeout(mut self, timeout: Duration) -> Self {
        self.connect_timeout = timeout;
        self
    }

    /// Limits the size of a response body. Reading stops at the limit, whether or
    /// not the server announced the size, and the request fails with
    /// [`ZatcaError::ResponseTooLarge`].
    pub fn max_response_bytes(mut self, bytes: usize) -> Self {
        self.max_response_bytes = bytes;
        self
    }

    /// Sends the requests to another address, such as a test server or a gateway
    /// that you are allowed to use. **It receives the credentials and invoices.**
    ///
    /// The operation is added to the end of the path. The environment still decides
    /// which credentials the client takes. A production client only takes an `https`
    /// address, or `http` to this machine (`localhost`, `127.0.0.1`, `[::1]`) if you
    /// set no [`proxy`](Self::proxy).
    pub fn endpoint(mut self, url: impl Into<String>) -> Self {
        self.endpoint = Some(url.into());
        self
    }

    /// Sends every request through this HTTP proxy, whatever the proxy settings of
    /// the system are. The URL can have a user name and password.
    ///
    /// Without this, `https` requests use the proxy settings of the system:
    /// `HTTPS_PROXY`, `ALL_PROXY` and `NO_PROXY`, then on Windows and macOS the
    /// system configuration. The settings are read when the client is built. Such a
    /// proxy only relays the encrypted connection. A request to a plain `http`
    /// endpoint never uses them, because the proxy would see its credentials.
    pub fn proxy(mut self, url: impl Into<String>) -> Self {
        self.proxy = ProxyChoice::Url(url.into());
        self
    }

    /// Connects directly, and ignores the proxy settings of the system.
    pub fn no_proxy(mut self) -> Self {
        self.proxy = ProxyChoice::Direct;
        self
    }

    /// Makes the sandbox answer every clearance as if ZATCA had disabled clearance, to try
    /// what your application does then. [`clear_standard_invoice`] fails with
    /// [`ZatcaError::ClearanceDisabled`], and [`report_standard_invoice`] works as always.
    ///
    /// Only for tests: [`build`](Self::build) refuses it for every environment except
    /// [`Environment::NonProduction`], and for an [`endpoint`](Self::endpoint) on ZATCA's
    /// server that is not the sandbox. It sends the clearance with the header
    /// `Clearance-Status: 0` in place of `1` and changes nothing at ZATCA.
    ///
    /// [`clear_standard_invoice`]: ZatcaClient::clear_standard_invoice
    /// [`report_standard_invoice`]: ZatcaClient::report_standard_invoice
    pub fn disable_sandbox_clearance(mut self) -> Self {
        self.sandbox_clearance_disabled = true;
        self
    }

    /// Creates the client.
    ///
    /// # Errors
    /// - [`ZatcaError::ClientConfig`] for a setting that cannot be used.
    /// - [`ZatcaError::Http`] if the HTTP client cannot be created.
    pub fn build(self) -> Result<ZatcaClient, ZatcaError> {
        self.build_with(std::env::var_os(RETIRED_ENDPOINT_VARIABLE).as_deref())
    }

    /// `retired` is the value of [`RETIRED_ENDPOINT_VARIABLE`], so tests do not have
    /// to change the environment of the process.
    fn build_with(self, retired: Option<&std::ffi::OsStr>) -> Result<ZatcaClient, ZatcaError> {
        if self.timeout.is_zero() {
            return Err(ZatcaError::ClientConfig(
                ClientConfigProblem::InvalidTimeout,
            ));
        }
        if self.connect_timeout.is_zero() {
            return Err(ZatcaError::ClientConfig(
                ClientConfigProblem::InvalidConnectTimeout,
            ));
        }
        if self.max_response_bytes == 0 {
            return Err(ZatcaError::ClientConfig(
                ClientConfigProblem::InvalidMaxResponseBytes,
            ));
        }
        if let ProxyChoice::Url(url) = &self.proxy
            && !is_proxy_url(url)
        {
            return Err(ZatcaError::ClientConfig(ClientConfigProblem::InvalidProxy));
        }
        let base_url = match &self.endpoint {
            Some(url) => {
                let proxied = matches!(self.proxy, ProxyChoice::Url(_));
                custom_endpoint(url, self.config.env(), proxied)?
            }
            // A program that still sets the variable expects its own server. Sending
            // its invoices to ZATCA instead would be worse than not starting.
            None if retired.is_some_and(|value| !value.is_empty()) => {
                return Err(ZatcaError::ClientConfig(
                    ClientConfigProblem::EndpointVariable,
                ));
            }
            None => self.config.env().endpoint_url().to_string(),
        };
        if self.sandbox_clearance_disabled
            && (self.config.env() != Environment::NonProduction
                || is_zatca_beyond_sandbox(&base_url))
        {
            return Err(ZatcaError::ClientConfig(ClientConfigProblem::SandboxOnly));
        }
        Ok(ZatcaClient {
            #[cfg(not(target_arch = "wasm32"))]
            _client: self
                .http_client(&base_url)?
                .build()
                .map_err(|e| ZatcaError::Http(e.to_string()))?,
            config: self.config,
            base_url,
            timeout: self.timeout,
            connect_timeout: self.connect_timeout,
            max_response_bytes: self.max_response_bytes,
            sandbox_clearance_disabled: self.sandbox_clearance_disabled,
        })
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn http_client(&self, base_url: &str) -> Result<reqwest::ClientBuilder, ZatcaError> {
        let mut builder = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            // By default reqwest sends a request again when an HTTP/2 server refuses it.
            .retry(reqwest::retry::never())
            .timeout(self.timeout)
            .connect_timeout(self.connect_timeout);
        match &self.proxy {
            ProxyChoice::Url(url) => {
                let proxy = reqwest::Proxy::all(url)
                    .map_err(|_| ZatcaError::ClientConfig(ClientConfigProblem::InvalidProxy))?;
                builder = builder.proxy(proxy);
            }
            ProxyChoice::System if base_url.starts_with("https:") => {}
            ProxyChoice::System | ProxyChoice::Direct => builder = builder.no_proxy(),
        }
        #[cfg(target_os = "android")]
        let builder = {
            let roots = rustls::RootCertStore {
                roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
            };
            // Deprecated since rustls 0.23.48 only because ring has no post-quantum key exchange.
            #[allow(deprecated)]
            let provider = rustls::crypto::ring::default_provider();
            let tls = rustls::ClientConfig::builder_with_provider(std::sync::Arc::new(provider))
                .with_safe_default_protocol_versions()
                .map_err(|e| ZatcaError::Http(e.to_string()))?
                .with_root_certificates(roots)
                .with_no_client_auth();
            builder.tls_backend_preconfigured(tls)
        };
        Ok(builder)
    }
}

/// Parses an absolute `http` or `https` URL that the client can connect to.
fn parse_http_url(url: &str) -> Option<http::Uri> {
    let uri: http::Uri = url.parse().ok()?;
    let authority = uri.authority()?;
    let host = authority.host();
    // `http::Uri` accepts any text after a bracketed host, and any port.
    let host_and_port = authority.as_str().rsplit('@').next()?;
    let valid_port = match host_and_port.strip_prefix(host)? {
        "" => true,
        rest => rest.strip_prefix(':').is_some_and(|port| {
            port.bytes().all(|byte| byte.is_ascii_digit()) && port.parse::<u16>().is_ok()
        }),
    };
    let valid_host = match host.strip_prefix('[') {
        Some(rest) => rest
            .strip_suffix(']')
            .is_some_and(|address| address.parse::<std::net::Ipv6Addr>().is_ok()),
        None => !host.is_empty(),
    };
    // reqwest sends with a stricter parser. What it refuses must fail here, not on
    // the first request.
    #[cfg(not(target_arch = "wasm32"))]
    let valid_host = valid_host && reqwest::Url::parse(url).is_ok();
    (matches!(uri.scheme_str(), Some("http" | "https")) && valid_host && valid_port).then_some(uri)
}

fn is_proxy_url(url: &str) -> bool {
    parse_http_url(url).is_some()
}

/// Checks a custom endpoint and returns it with a trailing slash. `proxied` tells
/// whether the caller chose a proxy, which can be another machine and reads plain `http`.
fn custom_endpoint(url: &str, env: Environment, proxied: bool) -> Result<String, ZatcaError> {
    let problem = ClientConfigProblem::InvalidEndpoint;
    let uri = parse_http_url(url).ok_or(ZatcaError::ClientConfig(problem))?;
    if uri.query().is_some() || url.contains(['#', '@']) {
        return Err(ZatcaError::ClientConfig(problem));
    }
    let host = uri.host().unwrap_or_default();
    if env == Environment::Production
        && uri.scheme_str() == Some("http")
        && (proxied || !is_loopback(host))
    {
        return Err(ZatcaError::ClientConfig(
            ClientConfigProblem::InsecureEndpoint,
        ));
    }
    // Rendered from the parsed URL: the scheme is in lower case, the host as given.
    let base = uri.to_string();
    Ok(if base.ends_with('/') {
        base
    } else {
        format!("{base}/")
    })
}

/// Whether a base URL is on ZATCA's own server but is not the sandbox there, so the
/// environment of the client is wrong. It cannot see where another server forwards to.
fn is_zatca_beyond_sandbox(base_url: &str) -> bool {
    let sandbox = http::Uri::from_static(Environment::NonProduction.endpoint_url());
    base_url.parse::<http::Uri>().is_ok_and(|uri| {
        // A host can end with the dot of the DNS root.
        let host = uri.host().unwrap_or_default().trim_end_matches('.');
        sandbox
            .host()
            .is_some_and(|zatca| host.eq_ignore_ascii_case(zatca))
            && uri.path() != sandbox.path()
    })
}

fn is_loopback(host: &str) -> bool {
    host.eq_ignore_ascii_case("localhost")
        || host
            .trim_matches(['[', ']'])
            .parse::<std::net::IpAddr>()
            .is_ok_and(|address| address.is_loopback())
}

#[cfg(test)]
#[path = "client_tests.rs"]
mod tests;
