//! What surrounds the application: ZATCA's gateway and certificate authority, and a till.
use base64ct::{Base64, Encoding};
use fatoora_core::Decimal;
use fatoora_core::api::{ProductionCsid, ZatcaClient};
use fatoora_core::config::Environment;
use fatoora_core::csr::{Csr, CsrProperties, SigningKey};
use fatoora_core::invoice::sign::InvoiceSigner;
use fatoora_core::invoice::{
    Address, Buyer, ChainPosition, CountryCode, Delivery, InvoiceBuilder, InvoiceSubType,
    InvoiceType, LineItem, OriginalInvoiceRef, OtherId, PaymentMeans, Seller, SignedInvoice,
    VatCategory, VatId,
};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use uuid::Uuid;
use x509_cert::builder::profile::BuilderProfile;
use x509_cert::builder::{Builder, CertificateBuilder};
use x509_cert::der::{Decode, Encode};
use x509_cert::ext::Extension;
use x509_cert::name::Name;
use x509_cert::spki::SubjectPublicKeyInfoRef;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub const ENV: Environment = Environment::Simulation;
pub const REPORTING: &str = "/invoices/reporting/single";
pub const CLEARANCE: &str = "/invoices/clearance/single";
pub const COMPLIANCE: &str = "/compliance/invoices";

/// What the gateway does with one request.
pub enum Answer {
    /// Answers with this HTTP status, headers and body.
    Http(u16, Vec<(&'static str, String)>, String),
    /// Receives the whole request, then closes the connection without an answer.
    Lost,
    /// Announces a longer body than it sends.
    CutOff(u16, String),
}

pub fn answer(status: u16, body: Value) -> Answer {
    Answer::Http(status, vec![], body.to_string())
}

#[derive(Clone, Debug)]
pub struct Request {
    pub method: String,
    pub path: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Request {
    pub fn header(&self, name: &str) -> Option<&str> {
        let found = self.headers.iter().find(|(header, _)| header == name);
        found.map(|(_, value)| value.as_str())
    }

    pub fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap()
    }
}

/// A gateway on this machine that gives the answers in order, one for each request, and keeps
/// what it received. It refuses further connections after the last answer.
pub struct Gateway {
    endpoint: String,
    requests: Arc<Mutex<Vec<Request>>>,
}

impl Gateway {
    pub fn start(answers: impl IntoIterator<Item = Answer> + Send + 'static) -> Self {
        Self::start_with(answers.into_iter().map(|answer| {
            Box::new(move |_: &Request| answer) as Box<dyn FnOnce(&Request) -> Answer + Send>
        }))
    }

    /// Like [`start`](Self::start), for answers that depend on the request.
    pub fn start_with(
        answers: impl Iterator<Item = Box<dyn FnOnce(&Request) -> Answer + Send>>,
    ) -> Self {
        let answers: Vec<_> = answers.collect();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let endpoint = format!("http://{}", listener.local_addr().unwrap());
        let requests = Arc::new(Mutex::new(Vec::new()));
        let received = requests.clone();
        std::thread::spawn(move || {
            for answer in answers {
                let (mut stream, _) = listener.accept().unwrap();
                let request = read_request(&stream);
                let answer = answer(&request);
                received.lock().unwrap().push(request);
                send(&mut stream, answer);
            }
        });
        Self { endpoint, requests }
    }

    pub fn client(&self) -> ZatcaClient {
        client(&self.endpoint)
    }

    pub fn requests(&self) -> Vec<Request> {
        self.requests.lock().unwrap().clone()
    }

    pub fn paths(&self) -> Vec<String> {
        self.requests().into_iter().map(|r| r.path).collect()
    }
}

fn client(endpoint: &str) -> ZatcaClient {
    ZatcaClient::builder(ENV)
        .endpoint(endpoint)
        .timeout(Duration::from_secs(20))
        .build()
        .unwrap()
}

/// A client for an address where nothing answers.
pub fn offline_client() -> ZatcaClient {
    client("http://127.0.0.1:9")
}

fn read_request(stream: &TcpStream) -> Request {
    stream
        .set_read_timeout(Some(Duration::from_secs(20)))
        .unwrap();
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    let mut words = line.split_whitespace().map(str::to_owned);
    let (method, path) = (words.next().unwrap(), words.next().unwrap());
    let mut headers = Vec::new();
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        let Some((name, value)) = line.trim_end().split_once(':') else {
            break;
        };
        headers.push((name.to_ascii_lowercase(), value.trim().to_owned()));
    }
    let length = headers.iter().find(|(name, _)| name == "content-length");
    let mut body = vec![0; length.map_or(0, |(_, value)| value.parse().unwrap())];
    reader.read_exact(&mut body).unwrap();
    Request {
        method,
        path,
        headers,
        body,
    }
}

fn send(stream: &mut TcpStream, answer: Answer) {
    let (status, headers, body, missing) = match answer {
        Answer::Http(status, headers, body) => (status, headers, body, 0),
        Answer::CutOff(status, body) => (status, vec![], body, 100),
        Answer::Lost => return,
    };
    let length = body.len() + missing;
    let headers: String = headers
        .iter()
        .map(|(name, value)| format!("{name}: {value}\r\n"))
        .collect();
    write!(
        stream,
        "HTTP/1.1 {status} Answer\r\nConnection: close\r\nContent-Length: {length}\r\n{headers}\r\n{body}"
    )
    .unwrap();
}

/// The CSR of a device, for the key that it generates.
pub fn new_device(key: &SigningKey) -> Result<Csr> {
    let properties = CsrProperties::from_file(asset("csr.properties"))?;
    Ok(properties.build(key, ENV)?)
}

pub fn asset(name: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/assets/examples")
        .join(name)
}

/// The body with credentials for the CSR in a request, as ZATCA's API gives them. `status` is
/// the `dispositionMessage`.
pub fn credentials_for(csr: &[u8], request_id: u64, status: &str) -> Value {
    let token = Base64::encode_string(Base64::encode_string(&issue(csr)).as_bytes());
    json!({
        "requestID": request_id,
        "dispositionMessage": status,
        "binarySecurityToken": token,
        "secret": format!("secret-{request_id}"),
    })
}

/// The DER of the CSR that a request for credentials has.
pub fn csr_in(request: &Request) -> Vec<u8> {
    let pem = Base64::decode_vec(request.json()["csr"].as_str().unwrap()).unwrap();
    Csr::from_pem(std::str::from_utf8(&pem).unwrap())
        .unwrap()
        .to_der()
        .unwrap()
}

/// Issues a certificate for a CSR, with the VAT number and invoice types that it asks for.
fn issue(csr: &[u8]) -> Vec<u8> {
    struct Profile(Name, Vec<Extension>);
    impl BuilderProfile for Profile {
        fn get_issuer(&self, _: &Name) -> Name {
            "CN=Test authority,C=SA".parse().unwrap()
        }
        fn get_subject(&self) -> Name {
            self.0.clone()
        }
        fn build_extensions(
            &self,
            _: SubjectPublicKeyInfoRef<'_>,
            _: SubjectPublicKeyInfoRef<'_>,
            _: &x509_cert::TbsCertificate,
        ) -> x509_cert::builder::Result<Vec<Extension>> {
            Ok(self.1.clone())
        }
    }
    let request = x509_cert::request::CertReq::from_der(csr).unwrap().info;
    let extensions = request.attributes.iter().flat_map(|attribute| {
        let value = attribute.values.iter().next().unwrap().to_der().unwrap();
        Vec::<Extension>::from_der(&value).unwrap()
    });
    let builder = CertificateBuilder::new(
        Profile(request.subject.clone(), extensions.collect()),
        x509_cert::serial_number::SerialNumber::from(7u32),
        x509_cert::time::Validity::from_now(Duration::from_secs(3600)).unwrap(),
        request.public_key.clone(),
    )
    .unwrap();
    let authority = k256::ecdsa::SigningKey::from_slice(&[0x5a; 32]).unwrap();
    let certificate = builder
        .build::<_, k256::ecdsa::DerSignature>(&authority)
        .unwrap();
    certificate.to_der().unwrap()
}

/// A device that finished its onboarding.
pub struct Device {
    pub signer: InvoiceSigner,
    pub credentials: ProductionCsid,
}

pub fn device() -> Device {
    let key = SigningKey::generate();
    let csr = new_device(&key).unwrap().to_der().unwrap();
    let body = credentials_for(&csr, 1, "ISSUED").to_string();
    let credentials = ProductionCsid::decode_response(ENV, 200, body.as_bytes()).unwrap();
    let signer = InvoiceSigner::new(credentials.certificate().unwrap(), key).unwrap();
    Device {
        signer,
        credentials,
    }
}

pub const SIMPLIFIED: InvoiceType = InvoiceType::Tax(InvoiceSubType::Simplified);
pub const STANDARD: InvoiceType = InvoiceType::Tax(InvoiceSubType::Standard);

fn address(city: &str) -> Result<Address> {
    Ok(Address::new(
        CountryCode::parse("SA")?,
        city,
        "King Fahd Road",
        "1234",
        "12222",
    )
    .with_additional_number("5678")
    .with_district("Olaya"))
}

/// Three notebooks at SAR 33.35, issued now: SAR 100.05 and SAR 15.01 VAT.
pub fn sale(kind: InvoiceType, position: ChainPosition) -> Result<InvoiceBuilder> {
    let is_simplified = kind.is_simplified();
    let builder = InvoiceBuilder::new(kind)
        .id(format!("INV-{}", position.invoice_counter()))
        .uuid(Uuid::new_v4().into())
        .issue_datetime(chrono::Utc::now().into())
        .currency("SAR".parse()?)
        .chain_position(position)
        .seller(Seller::new(
            "Example Store",
            address("Riyadh")?,
            VatId::parse("399999999900003")?,
            Some(OtherId::with_scheme("7003339333", "CRN")),
        ))
        .payment_means(PaymentMeans::new("10"))
        .vat_category(VatCategory::Standard)
        .line_item(LineItem::new(
            "Notebook",
            Decimal::from(3),
            "PCE",
            "33.35".parse()?,
            Decimal::from(15),
            VatCategory::Standard,
        )?);
    if is_simplified {
        return Ok(builder);
    }
    let today = chrono::Utc::now().date_naive().to_string();
    Ok(builder
        .buyer(Buyer::new(
            "Example Buyer",
            address("Jeddah")?,
            Some(VatId::parse("310122393500003")?),
            None,
        ))
        .delivery(Delivery::default().with_actual_date(today.parse()?)))
}

/// A credit or debit note for an earlier invoice.
pub fn note(
    kind: InvoiceType,
    position: ChainPosition,
    original: &SignedInvoice,
) -> Result<InvoiceBuilder> {
    Ok(sale(kind, position)?
        .billing_reference(OriginalInvoiceRef::new(original.data().id()))
        .payment_instruction("Return of goods"))
}
