use super::*;
use crate::ErrorKind;
use crate::api::{ProductionCsid, ValidationResponse};
use crate::invoice::SignedInvoice;
use std::io::{ErrorKind as IoErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

const STANDARD: &str =
    include_str!("../../tests/fixtures/invoices/Standard/Invoice/Standard_Invoice.xml");

fn details(error: ZatcaError) -> serde_json::Value {
    serde_json::from_str(&crate::Error::from(error).details_json()).unwrap()
}

#[track_caller]
fn rejected(builder: ZatcaClientBuilder, problem: ClientConfigProblem, reason: &str) {
    let error = builder.build_with(None).expect_err("rejected setting");
    assert_config_error(error, problem, reason);
}

#[track_caller]
fn assert_config_error(error: ZatcaError, problem: ClientConfigProblem, reason: &str) {
    assert!(
        matches!(&error, ZatcaError::ClientConfig(found) if *found == problem),
        "{error:?}"
    );
    assert_eq!(error.kind(), ErrorKind::InvalidInput);
    assert_eq!(error.http_status(), None);
    assert!(!error.is_transient());
    assert!(error.to_string().contains(&problem.to_string()));
    let source = std::error::Error::source(&error).and_then(|source| source.downcast_ref());
    assert_eq!(source, Some(&problem));
    assert_eq!(
        details(error),
        serde_json::json!({"type": "client_config", "reason": reason, "transient": false, "unsent": true, "resend_to_confirm": false})
    );
}

fn builder() -> ZatcaClientBuilder {
    ZatcaClient::builder(Environment::NonProduction)
}

#[test]
fn defaults_apply_to_every_constructor() {
    for client in [
        ZatcaClient::new(Config::default()).unwrap(),
        ZatcaClient::new(Environment::NonProduction).unwrap(),
        builder().build().unwrap(),
        ZatcaClient::with_timeout(Config::default(), Duration::from_secs(60)).unwrap(),
        ZatcaClient::with_timeout(Environment::NonProduction, Duration::from_secs(60)).unwrap(),
    ] {
        assert_eq!(client.timeout(), Duration::from_secs(60));
        assert_eq!(client.connect_timeout(), Duration::from_secs(10));
        assert_eq!(client.max_response_bytes(), 16 * 1024 * 1024);
        assert_eq!(client.endpoint(), Environment::NonProduction.endpoint_url());
    }
}

#[test]
fn unusable_limits_are_rejected() {
    rejected(
        builder().timeout(Duration::ZERO),
        ClientConfigProblem::InvalidTimeout,
        "invalid_timeout",
    );
    rejected(
        builder().connect_timeout(Duration::ZERO),
        ClientConfigProblem::InvalidConnectTimeout,
        "invalid_connect_timeout",
    );
    rejected(
        builder().max_response_bytes(0),
        ClientConfigProblem::InvalidMaxResponseBytes,
        "invalid_max_response_bytes",
    );
    // The overall timeout wins, so a longer connect timeout is not a mistake.
    let client = builder()
        .timeout(Duration::from_secs(1))
        .connect_timeout(Duration::MAX)
        .max_response_bytes(usize::MAX)
        .build()
        .unwrap();
    assert_eq!(client.timeout(), Duration::from_secs(1));
}

#[test]
fn endpoints_are_checked() {
    for (url, expected) in [
        (
            "https://gateway.example/zatca",
            "https://gateway.example/zatca/",
        ),
        (
            "https://gateway.example/zatca/",
            "https://gateway.example/zatca/",
        ),
        (
            "HTTPS://gateway.example:8443",
            "https://gateway.example:8443/",
        ),
        ("http://mock:8080", "http://mock:8080/"),
        ("http://LOCALHOST:80/x", "http://LOCALHOST:80/x/"),
        ("https://[2001:db8::1]:8443", "https://[2001:db8::1]:8443/"),
    ] {
        assert_eq!(
            builder().endpoint(url).build().unwrap().endpoint(),
            expected
        );
    }
    for url in [
        "",
        "gateway.example",
        "gateway.example:443",
        "/relative",
        "ftp://gateway.example",
        "https://",
        "https://:443",
        "https://gateway.example:",
        "https://gateway.example:99999",
        "https://user:hidden@gateway.example",
        "https://gateway.example/?key=hidden",
        "https://gateway.example/#part",
        "https://gateway example",
        "http://[::1]evil.com:80",
        "http://[::1]evil.com",
        "https://[zz]/",
        "https://[127.0.0.1]/",
        "https://1.2.3.999/",
        "https://gateway.example:+443",
    ] {
        rejected(
            builder().endpoint(url),
            ClientConfigProblem::InvalidEndpoint,
            "invalid_endpoint",
        );
    }
}

#[test]
fn production_does_not_send_credentials_in_the_clear() {
    let production = || ZatcaClient::builder(Environment::Production);
    for url in [
        "http://gateway.example",
        "http://10.0.0.1",
        "http://localhost.example",
        "http://127.0.0.1.example",
        "http://[2001:db8::1]:80",
    ] {
        rejected(
            production().endpoint(url),
            ClientConfigProblem::InsecureEndpoint,
            "insecure_endpoint",
        );
    }
    for url in [
        "https://gateway.example",
        "http://localhost:8080",
        "http://127.0.0.1:8080",
        "http://[::1]:8080",
    ] {
        assert!(production().endpoint(url).build().is_ok(), "{url}");
    }
    // A proxy can be another machine, and it reads what goes to an http endpoint.
    let proxied = |url| {
        production()
            .endpoint(url)
            .proxy("http://proxy.example:3128")
    };
    rejected(
        proxied("http://localhost:8080"),
        ClientConfigProblem::InsecureEndpoint,
        "insecure_endpoint",
    );
    assert!(proxied("https://gateway.example").build().is_ok());
    let direct = proxied("http://localhost:8080").no_proxy();
    assert!(direct.build().is_ok());
}

#[test]
fn the_retired_variable_never_moves_a_client() {
    let value = Some(std::ffi::OsStr::new("http://127.0.0.1:9"));
    for env in [
        Environment::NonProduction,
        Environment::Simulation,
        Environment::Production,
    ] {
        let builder = || ZatcaClient::builder(env);
        assert_config_error(
            builder().build_with(value).unwrap_err(),
            ClientConfigProblem::EndpointVariable,
            "endpoint_variable",
        );
        let explicit = builder()
            .endpoint("https://gateway.example")
            .build_with(value)
            .unwrap();
        assert_eq!(explicit.endpoint(), "https://gateway.example/");
        let empty = builder()
            .build_with(Some(std::ffi::OsStr::new("")))
            .unwrap();
        assert_eq!(empty.endpoint(), env.endpoint_url());
    }
}

#[test]
fn clearance_can_only_be_disabled_in_the_sandbox() {
    for env in [Environment::Simulation, Environment::Production] {
        // Another address does not change what the credentials are for.
        for endpoint in [None, Some("https://gateway.example")] {
            let mut builder = ZatcaClient::builder(env).disable_sandbox_clearance();
            if let Some(url) = endpoint {
                builder = builder.endpoint(url);
            }
            rejected(builder, ClientConfigProblem::SandboxOnly, "sandbox_only");
        }
    }
    // Nor does the environment, if the address is ZATCA's own for real invoices.
    for endpoint in [
        Environment::Simulation.endpoint_url(),
        Environment::Production.endpoint_url(),
        "https://gw-fatoora.zatca.gov.sa/e-invoicing/core",
        "https://GW-Fatoora.zatca.gov.sa.:443/e-invoicing/core/",
        "https://gw-fatoora.zatca.gov.sa/e-invoicing/developer-portal/../core/",
        "https://gw-fatoora.zatca.gov.sa",
    ] {
        rejected(
            builder().endpoint(endpoint).disable_sandbox_clearance(),
            ClientConfigProblem::SandboxOnly,
            "sandbox_only",
        );
        assert!(builder().endpoint(endpoint).build().is_ok(), "{endpoint}");
    }
    for endpoint in [
        "http://127.0.0.1:8080/e-invoicing/core",
        "https://gw-fatoora.zatca.gov.sa/e-invoicing/developer-portal",
    ] {
        let client = builder().endpoint(endpoint).disable_sandbox_clearance();
        assert_eq!(client.build().unwrap().endpoint(), format!("{endpoint}/"));
    }
    let client = builder().disable_sandbox_clearance().build().unwrap();
    assert_eq!(client.endpoint(), Environment::NonProduction.endpoint_url());
    let printed = format!("{:?} {client:?}", builder().disable_sandbox_clearance());
    assert_eq!(
        printed.matches("sandbox_clearance_disabled: true").count(),
        2
    );
}

#[test]
fn proxies_are_checked_and_their_passwords_stay_hidden() {
    for url in [
        "",
        "proxy.example:8080",
        "socks5://proxy.example",
        "http://",
    ] {
        rejected(
            builder().proxy(url),
            ClientConfigProblem::InvalidProxy,
            "invalid_proxy",
        );
    }
    let builder = builder().proxy("http://user:hidden@proxy.example:8080");
    let printed = format!("{builder:?} {:?}", builder.clone().build().unwrap());
    assert!(!printed.contains("hidden"), "{printed}");
    assert!(printed.contains("custom"), "{printed}");
    assert!(format!("{:?}", ZatcaClient::builder(Environment::Simulation)).contains("system"));
    assert!(format!("{:?}", builder.no_proxy()).contains("none"));
}

// Transport tests. Each server is a plain socket, so it can misbehave exactly.

/// Accepts connections until dropped and counts the requests it reads.
struct Server {
    endpoint: String,
    requests: Arc<AtomicUsize>,
    connections: Arc<AtomicUsize>,
}

impl Server {
    /// `answer` gets each request's index and stream, and says whether to keep the
    /// connection.
    fn start(answer: impl Fn(usize, &mut TcpStream) -> bool + Send + Sync + 'static) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let endpoint = format!("http://{}", listener.local_addr().unwrap());
        let requests = Arc::new(AtomicUsize::new(0));
        let connections = Arc::new(AtomicUsize::new(0));
        let answer = Arc::new(answer);
        let (seen, accepted) = (requests.clone(), connections.clone());
        // The threads end with the test process.
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                accepted.fetch_add(1, Ordering::SeqCst);
                let (seen, answer) = (seen.clone(), answer.clone());
                std::thread::spawn(move || {
                    let mut stream = stream.unwrap();
                    while read_request(&mut stream) {
                        if !answer(seen.fetch_add(1, Ordering::SeqCst), &mut stream) {
                            break;
                        }
                    }
                });
            }
        });
        Self {
            endpoint,
            requests,
            connections,
        }
    }

    fn requests(&self) -> usize {
        self.requests.load(Ordering::SeqCst)
    }

    fn connections(&self) -> usize {
        self.connections.load(Ordering::SeqCst)
    }

    fn client(&self) -> ZatcaClientBuilder {
        builder().endpoint(&self.endpoint)
    }
}

/// Reads one HTTP/1.1 request with a `Content-Length` body.
fn read_request(stream: &mut TcpStream) -> bool {
    let mut head = Vec::new();
    let mut byte = [0];
    while !head.ends_with(b"\r\n\r\n") {
        match stream.read(&mut byte) {
            Ok(1) => head.push(byte[0]),
            _ => return false,
        }
    }
    let head = String::from_utf8(head).unwrap().to_ascii_lowercase();
    let length = head
        .lines()
        .find_map(|line| line.strip_prefix("content-length: "))
        .map_or(0, |value| value.parse().unwrap());
    stream.read_exact(&mut vec![0; length]).is_ok()
}

fn respond(stream: &mut TcpStream, status: u16, body: &str) -> bool {
    write!(
        stream,
        "HTTP/1.1 {status} Test\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    )
    .is_ok()
}

fn stall() -> bool {
    std::thread::sleep(Duration::from_secs(60));
    false
}

fn invoice() -> SignedInvoice {
    SignedInvoice::from_xml(STANDARD).unwrap()
}

fn production() -> ProductionCsid {
    ProductionCsid::new(Environment::NonProduction, None, "token", "secret")
}

async fn clear(client: &ZatcaClient) -> Result<ValidationResponse, ZatcaError> {
    client
        .clear_standard_invoice(&invoice(), &production(), None)
        .await
}

const CLEARED: &str = r#"{"validationResults":{"status":"PASS"},"clearanceStatus":"CLEARED"}"#;

#[tokio::test]
async fn a_failed_connection_is_a_transient_network_error() {
    // Nothing listens on port 1. A port that was just free could go to another test.
    let client = builder().endpoint("http://127.0.0.1:1").build().unwrap();
    let error = clear(&client).await.unwrap_err();
    assert!(matches!(error, ZatcaError::ConnectFailed(_)), "{error:?}");
    assert!(error.is_transient());
    assert!(error.is_unsent());
    // The cause, which reqwest leaves out of its own message.
    assert!(error.to_string().contains("tcp connect error"), "{error}");
}

#[tokio::test]
async fn the_connect_timeout_ends_a_stalled_handshake() {
    // Accepts the connection and never answers the TLS handshake.
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = format!("https://{}", listener.local_addr().unwrap());
    let client = builder()
        .endpoint(endpoint)
        .no_proxy()
        .connect_timeout(Duration::from_millis(100))
        .build()
        .unwrap();
    let started = std::time::Instant::now();
    let error = clear(&client).await.unwrap_err();
    assert!(matches!(error, ZatcaError::ConnectFailed(_)), "{error:?}");
    assert!(started.elapsed() < Duration::from_secs(30));
}

#[tokio::test]
async fn the_timeout_covers_stalled_headers_and_bodies() {
    let timeout = Duration::from_millis(200);
    let headers = Server::start(|_, _| stall());
    let error = clear(&headers.client().timeout(timeout).build().unwrap())
        .await
        .unwrap_err();
    assert!(matches!(error, ZatcaError::NetworkError(_)), "{error:?}");

    let body = Server::start(|_, stream| {
        stream
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\n{")
            .unwrap();
        stall()
    });
    let error = clear(&body.client().timeout(timeout).build().unwrap())
        .await
        .unwrap_err();
    assert!(
        matches!(
            error,
            ZatcaError::ResponseRead {
                http_status: 200,
                ..
            }
        ),
        "{error:?}"
    );
    assert!(error.is_transient());
    assert_eq!((headers.requests(), body.requests()), (1, 1));
}

#[tokio::test]
async fn a_response_may_be_exactly_as_large_as_the_limit() {
    let server = Server::start(|_, stream| respond(stream, 200, CLEARED));
    let client = |limit| server.client().max_response_bytes(limit).build().unwrap();
    assert!(clear(&client(CLEARED.len())).await.is_ok());
    let error = clear(&client(CLEARED.len() - 1)).await.unwrap_err();
    assert!(
        matches!(error, ZatcaError::ResponseTooLarge { http_status: 200, limit } if limit == CLEARED.len() - 1),
        "{error:?}"
    );
    assert_eq!(error.http_status(), Some(200));
    assert_eq!(error.kind(), ErrorKind::Network);
    assert!(!error.is_transient());
    assert_eq!(
        details(error),
        serde_json::json!({
            "type": "api_response_too_large", "http_status": 200,
            "limit": CLEARED.len() - 1, "transient": false, "unsent": false, "resend_to_confirm": true,
        })
    );
}

#[tokio::test]
async fn an_announced_size_is_refused_before_the_body_arrives() {
    let server = Server::start(|_, stream| {
        stream
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 99999999999\r\n\r\n")
            .unwrap();
        stall()
    });
    let error = clear(&server.client().build().unwrap()).await.unwrap_err();
    assert!(
        matches!(
            error,
            ZatcaError::ResponseTooLarge {
                http_status: 200,
                ..
            }
        ),
        "{error:?}"
    );
    assert!(!error.is_transient());
}

/// Sends body parts until the client hangs up, and returns how many bytes went out.
fn flood(stream: &mut TcpStream, chunked: bool) -> usize {
    let part = [b'x'; 1024];
    let mut sent = 0;
    loop {
        let result = if chunked {
            stream
                .write_all(b"400\r\n")
                .and_then(|()| stream.write_all(&part))
                .and_then(|()| stream.write_all(b"\r\n"))
        } else {
            stream.write_all(&part)
        };
        match result {
            Ok(()) => sent += part.len(),
            Err(error) => {
                assert!(matches!(
                    error.kind(),
                    IoErrorKind::BrokenPipe
                        | IoErrorKind::ConnectionReset
                        | IoErrorKind::ConnectionAborted
                ));
                return sent;
            }
        }
    }
}

#[tokio::test(flavor = "multi_thread")] // Hanging up happens in the background.
async fn endless_bodies_stop_at_the_limit() {
    for (head, chunked) in [
        (
            "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n",
            true,
        ),
        // Neither a length nor chunks: the body ends when the connection does.
        ("HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n", false),
    ] {
        let (sent, received) = std::sync::mpsc::channel();
        let sent = std::sync::Mutex::new(sent);
        let server = Server::start(move |_, stream| {
            stream.write_all(head.as_bytes()).unwrap();
            let _ = sent.lock().unwrap().send(flood(stream, chunked));
            false
        });
        let client = server.client().max_response_bytes(64 * 1024).build();
        let error = clear(&client.unwrap()).await.unwrap_err();
        assert!(
            matches!(
                error,
                ZatcaError::ResponseTooLarge {
                    http_status: 200,
                    limit: 65536
                }
            ),
            "{error:?}"
        );
        // The client hung up; it did not drain the body. The rest is socket buffers.
        let sent = received.recv_timeout(Duration::from_secs(30)).unwrap();
        assert!(sent < 64 * 1024 * 1024, "{sent}");
    }
}

#[tokio::test]
async fn credential_error_statuses_survive_an_oversized_body() {
    let server = Server::start(|_, stream| respond(stream, 401, &"x".repeat(2000)));
    let client = server.client().max_response_bytes(1000).build().unwrap();
    let compliance = crate::api::ComplianceCsid::new(
        Environment::NonProduction,
        Some("1".into()),
        "token",
        "secret",
    );
    // The body only has a message, so the status is still the answer.
    let error = client.request_production_csid(&compliance).await;
    assert!(
        matches!(&error, Err(ZatcaError::Unauthorized(_))),
        "{error:?}"
    );
}

#[tokio::test]
async fn a_large_cleared_invoice_fits_the_default_limit() {
    use base64ct::{Base64, Encoding};
    // An invoice of 10 MB, about the largest that ZATCA takes.
    let xml = format!("<Invoice>{}</Invoice>", "x".repeat(10_000_000));
    let body = serde_json::json!({
        "validationResults": {"status": "PASS"},
        "clearanceStatus": "CLEARED",
        "clearedInvoice": Base64::encode_string(xml.as_bytes()),
    })
    .to_string();
    let size = body.len();
    assert!(size > 13_000_000);
    let server = Server::start(move |_, stream| respond(stream, 200, &body));
    let response = clear(&server.client().build().unwrap()).await.unwrap();
    assert_eq!(response.cleared_invoice_xml().unwrap(), Some(xml));

    let small = server.client().max_response_bytes(size - 1).build();
    assert!(matches!(
        clear(&small.unwrap()).await,
        Err(ZatcaError::ResponseTooLarge { .. })
    ));
}

#[tokio::test]
async fn redirects_are_answers_and_are_not_followed() {
    let target = Server::start(|_, stream| respond(stream, 200, CLEARED));
    let location = target.endpoint.clone();
    let server = Server::start(move |_, stream| {
        write!(
            stream,
            "HTTP/1.1 307 Test\r\nLocation: {location}/\r\nContent-Length: 0\r\n\r\n"
        )
        .is_ok()
    });
    let error = clear(&server.client().build().unwrap()).await.unwrap_err();
    assert_eq!(error.http_status(), Some(307));
    assert_eq!((server.requests(), target.requests()), (1, 0));
}

#[tokio::test]
async fn every_call_sends_one_request_over_a_reused_connection() {
    // Two answers, a server error, then a connection that closes without an answer.
    let server = Server::start(|index, stream| match index {
        0 | 1 => respond(stream, 200, CLEARED),
        2 => respond(stream, 503, ""),
        _ => false,
    });
    let client = server.client().build().unwrap();
    assert!(clear(&client).await.is_ok());
    assert!(clear(&client).await.is_ok());
    assert_eq!(clear(&client).await.unwrap_err().http_status(), Some(503));
    assert_eq!((server.requests(), server.connections()), (3, 1));
    let error = clear(&client).await.unwrap_err();
    assert!(matches!(error, ZatcaError::NetworkError(_)), "{error:?}");
    assert_eq!((server.requests(), server.connections()), (4, 1));
}

/// An HTTP/2 server that refuses every stream, counting them.
fn refusing_http2_server() -> (String, Arc<AtomicUsize>) {
    const HEADERS: u8 = 1;
    const RST_STREAM: u8 = 3;
    const SETTINGS: u8 = 4;
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = format!("http://{}", listener.local_addr().unwrap());
    let streams = Arc::new(AtomicUsize::new(0));
    let seen = streams.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let seen = seen.clone();
            std::thread::spawn(move || {
                let mut stream = stream.unwrap();
                stream.read_exact(&mut [0; 24]).unwrap(); // Client preface.
                stream
                    .write_all(&[0, 0, 0, SETTINGS, 0, 0, 0, 0, 0])
                    .unwrap();
                let mut head = [0; 9];
                while stream.read_exact(&mut head).is_ok() {
                    let length = u32::from_be_bytes([0, head[0], head[1], head[2]]);
                    if stream.read_exact(&mut vec![0; length as usize]).is_err() {
                        break;
                    }
                    let reply = match (head[3], head[4]) {
                        (HEADERS, _) => {
                            seen.fetch_add(1, Ordering::SeqCst);
                            let mut reply = vec![0, 0, 4, RST_STREAM, 0];
                            reply.extend(&head[5..]);
                            reply.extend([0, 0, 0, 7]); // REFUSED_STREAM
                            reply
                        }
                        (SETTINGS, 0) => vec![0, 0, 0, SETTINGS, 1, 0, 0, 0, 0],
                        _ => continue,
                    };
                    if stream.write_all(&reply).is_err() {
                        break;
                    }
                }
            });
        }
    });
    (endpoint, streams)
}

#[tokio::test]
async fn a_refused_http2_request_is_not_sent_again() {
    let send = async |builder: reqwest::ClientBuilder| {
        let (endpoint, streams) = refusing_http2_server();
        let client = builder.http2_prior_knowledge().build().unwrap();
        let result = client.post(&endpoint).body("invoice").send().await;
        assert!(result.is_err());
        streams.load(Ordering::SeqCst)
    };
    assert_eq!(send(builder().http_client("http:").unwrap()).await, 1);
    // What the setting prevents: the defaults of reqwest send it again.
    assert!(send(reqwest::Client::builder().no_proxy()).await > 1);
}

#[tokio::test]
async fn an_explicit_proxy_gets_the_requests() {
    let proxy = Server::start(|_, stream| respond(stream, 200, CLEARED));
    let direct = Server::start(|_, stream| respond(stream, 200, CLEARED));
    let client = direct.client().proxy(&proxy.endpoint).build().unwrap();
    assert!(clear(&client).await.is_ok());
    assert_eq!((proxy.requests(), direct.requests()), (1, 0));
    let client = direct.client().proxy(&proxy.endpoint).no_proxy();
    assert!(clear(&client.build().unwrap()).await.is_ok());
    assert_eq!((proxy.requests(), direct.requests()), (1, 1));
}

/// Runs a test of this file in a process of its own, with `variables` set.
fn run_worker(name: &str, variables: &[(&str, &str)]) {
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            &format!("api::client::tests::{name}"),
            "--ignored",
        ])
        .envs(variables.iter().copied())
        .env_remove("NO_PROXY")
        .env_remove("no_proxy")
        .output()
        .unwrap();
    let printed = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && printed.contains("1 passed"),
        "{printed}{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn ambient_variables_do_not_receive_requests() {
    let trap = Server::start(|_, stream| respond(stream, 502, ""));
    let server = Server::start(|_, stream| respond(stream, 200, CLEARED));
    run_worker(
        "ambient_worker",
        &[
            ("FATOORA_TEST_ENDPOINT", &server.endpoint),
            (RETIRED_ENDPOINT_VARIABLE, &trap.endpoint),
            ("HTTP_PROXY", &trap.endpoint),
            ("HTTPS_PROXY", &trap.endpoint),
            ("ALL_PROXY", &trap.endpoint),
        ],
    );
    assert_eq!(server.requests(), 1);
    // Only the https request to the proxy of the system: an opaque CONNECT tunnel.
    assert_eq!(trap.requests(), 1);
}

#[tokio::test]
#[ignore = "run by ambient_variables_do_not_receive_requests"]
async fn ambient_worker() {
    for env in [Environment::NonProduction, Environment::Production] {
        assert_config_error(
            ZatcaClient::new(Config::new(env)).unwrap_err(),
            ClientConfigProblem::EndpointVariable,
            "endpoint_variable",
        );
    }
    let client = builder()
        .endpoint(std::env::var("FATOORA_TEST_ENDPOINT").unwrap())
        .build()
        .unwrap();
    assert!(clear(&client).await.is_ok());
    // The proxy of the system applies to https, unless it is turned off. Without the
    // proxy nothing listens on this port.
    let secure = || builder().endpoint("https://127.0.0.1:1");
    assert!(clear(&secure().build().unwrap()).await.is_err());
    assert!(clear(&secure().no_proxy().build().unwrap()).await.is_err());
}

#[path = "http_response_tests.rs"]
mod http_response;
