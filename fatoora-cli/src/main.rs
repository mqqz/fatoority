//! Command-line interface for the `fatoora-core` ZATCA SDK.
//!
//! # Examples
//! ```bash
//! fatoora csr --csr-config csr.properties --generated-csr csr.pem --private-key key.pem
//! ```
use anyhow::{Context, Result, bail};
use base64ct::{Base64, Encoding};
use clap::{
    ArgGroup, Parser, Subcommand, ValueEnum,
    error::{ContextKind, ContextValue},
};
use fatoora_core::{
    certificate::{Certificate, PublicKey},
    config::Environment,
    csr::CsrProperties,
    invoice::{
        FinalizedInvoice, InvoiceHash, SignedInvoice, compute_invoice_hash,
        validation::{
            Severity, ValidationFinding, ValidationLocation, Validator, ZatcaStage,
            ZatcaStageStatus, ZatcaValidationOptions, ZatcaValidationReport,
        },
    },
};
use serde_json::json;
use std::io::Read;
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "fatoora", version)]
#[command(
    about = "ZATCA Phase 2 e-invoicing (Fatoora) from the command line: validate, sign, hash and QR-encode invoices"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Generate a CSR and private key for device onboarding.
    Csr {
        #[arg(long, help = "Path to CSR properties file")]
        csr_config: String,
        #[arg(
            long,
            conflicts_with = "public_key",
            help = "Write generated private key to this path"
        )]
        private_key: Option<String>,
        #[arg(long, help = "Write generated CSR to this path")]
        generated_csr: Option<String>,
        #[arg(long, help = "Output PEM instead of base64 DER")]
        pem: bool,
        #[arg(long, value_enum, default_value_t = CliEnvironment::NonProduction, help = "ZATCA environment for the certificate template")]
        env: CliEnvironment,
        #[arg(
            long,
            requires = "signature",
            help = "Public key of an external signer (HSM/KMS) instead of generating a key"
        )]
        public_key: Option<String>,
        #[arg(long, value_enum, default_value_t = KeyFormat::Pem, help = "Public key format")]
        public_key_format: KeyFormat,
        #[command(flatten)]
        external: ExternalSignature,
    },
    /// Print the 32 bytes an external signer must sign (invoice or CSR).
    Prehash {
        #[arg(long, requires = "cert", help = "Path to invoice XML")]
        invoice: Option<String>,
        #[arg(long, help = "Path to signing certificate")]
        cert: Option<String>,
        #[arg(long, value_enum, default_value_t = KeyFormat::Pem, help = "Certificate format")]
        cert_format: KeyFormat,
        #[arg(
            long,
            conflicts_with = "invoice",
            requires = "public_key",
            help = "Path to CSR properties file"
        )]
        csr_config: Option<String>,
        #[arg(long, help = "Public key of the external signer")]
        public_key: Option<String>,
        #[arg(long, value_enum, default_value_t = KeyFormat::Pem, help = "Public key format")]
        public_key_format: KeyFormat,
        #[arg(long, value_enum, default_value_t = CliEnvironment::NonProduction, help = "ZATCA environment for the certificate template (CSR)")]
        env: CliEnvironment,
        #[arg(long, value_enum, default_value_t = PrehashFormat::Base64, help = "Output encoding; raw writes the 32 bytes")]
        format: PrehashFormat,
    },
    /// Show a certificate's subject, issuer, validity and ZATCA fields, or save it as PEM.
    #[command(group(ArgGroup::new("source").required(true).args(["cert", "credentials"])))]
    CertInfo {
        #[arg(long, help = "Path to certificate")]
        cert: Option<String>,
        #[arg(
            long,
            help = "Path to ZATCA's JSON answer with credentials, to read the certificate from. The secret and the token are never printed"
        )]
        credentials: Option<String>,
        #[arg(
            long,
            value_enum,
            default_value_t = KeyFormat::Pem,
            conflicts_with = "credentials",
            help = "Certificate format"
        )]
        cert_format: KeyFormat,
        #[arg(long, value_enum, default_value_t = CertificateOutput::Text, help = "Output format; pem writes the certificate itself")]
        format: CertificateOutput,
    },
    /// Sign invoice XML with a certificate and key, or an external signature.
    Sign {
        #[arg(long, help = "Path to input invoice XML")]
        invoice: String,
        #[arg(long, help = "Path to signing certificate")]
        cert: String,
        #[arg(
            long,
            required_unless_present = "signature",
            conflicts_with = "signature",
            help = "Path to signing key"
        )]
        key: Option<String>,
        #[command(flatten)]
        external: ExternalSignature,
        #[arg(long, value_enum, default_value_t = KeyFormat::Pem, help = "Certificate format")]
        cert_format: KeyFormat,
        #[arg(long, value_enum, default_value_t = KeyFormat::Pem, help = "Key format")]
        key_format: KeyFormat,
        #[arg(long, help = "Write signed invoice XML to this path")]
        signed_invoice: Option<String>,
    },
    /// Validate invoice XML against the UBL schema or the full ZATCA profile.
    Validate {
        #[arg(long, help = "Path to invoice XML")]
        invoice: String,
        #[arg(long, value_enum, default_value_t = ValidationProfile::Xsd, help = "Validation profile")]
        profile: ValidationProfile,
        #[arg(long, value_enum, default_value_t = ValidationFormat::Text, help = "Output format")]
        format: ValidationFormat,
        #[arg(long, help = "Expected predecessor invoice hash (ZATCA profile)")]
        previous_invoice_hash: Option<String>,
        #[arg(
            long,
            help = "Evaluation instant in RFC3339 format; dates are read in Riyadh time (ZATCA profile)"
        )]
        evaluated_at: Option<String>,
    },
    /// Generate the base64 QR payload for an invoice.
    Qr {
        #[arg(long, help = "Path to invoice XML (finalized or signed)")]
        invoice: String,
        #[arg(
            long,
            help = "Fail if invoice is already signed (contains existing QR/signature fields)"
        )]
        fail_on_signed: bool,
    },
    /// Read the QR payload embedded in signed invoice XML.
    QrRead {
        #[arg(long, help = "Path to signed invoice XML")]
        invoice: String,
    },
    /// Calculate the invoice hash of a signed or unsigned invoice, for the next invoice.
    ///
    /// This is not a checksum of the file: the signature and the QR code are left out.
    /// It does not check the signature or the hash inside the invoice.
    GenerateHash {
        #[arg(long, help = "Path to invoice XML")]
        invoice: String,
    },
    /// Build the JSON payload for a reporting or clearance request.
    InvoiceRequest {
        #[arg(long, help = "Path to signed invoice XML")]
        invoice: String,
        #[arg(long, help = "Write JSON request payload to this path")]
        api_request: Option<String>,
    },
}

// A signature produced outside the CLI over the output of `fatoora prehash`.
// Not a doc comment: clap would use it as the description of every command that flattens this.
#[derive(clap::Args, Debug)]
struct ExternalSignature {
    #[arg(
        long,
        requires = "signature_format",
        help = "Path to an external signature over the prehash (binary file)"
    )]
    signature: Option<String>,
    #[arg(
        long,
        value_enum,
        requires = "signature",
        help = "Encoding of --signature"
    )]
    signature_format: Option<SignatureFormat>,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum SignatureFormat {
    /// DER ECDSA (AWS KMS, Google Cloud KMS)
    Der,
    /// 64-byte r || s (PKCS#11, Azure Key Vault)
    Raw,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum PrehashFormat {
    Base64,
    Hex,
    Raw,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum CliEnvironment {
    NonProduction,
    Simulation,
    Production,
}

impl From<CliEnvironment> for Environment {
    fn from(env: CliEnvironment) -> Self {
        match env {
            CliEnvironment::NonProduction => Environment::NonProduction,
            CliEnvironment::Simulation => Environment::Simulation,
            CliEnvironment::Production => Environment::Production,
        }
    }
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum KeyFormat {
    Pem,
    Der,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
enum ValidationProfile {
    Xsd,
    Zatca,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
enum ValidationFormat {
    Text,
    Json,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum CertificateOutput {
    Text,
    Json,
    Pem,
}

fn main() -> Result<ExitCode> {
    let cli = Cli::try_parse().unwrap_or_else(|error| without_values(error).exit());

    match cli.command {
        Commands::Csr {
            csr_config,
            private_key,
            generated_csr,
            pem,
            env,
            public_key,
            public_key_format,
            external,
        } => {
            let csr_config = read_csr_config(&csr_config)?;
            if let Some(public_key) = public_key {
                let public_key = read_public_key(&public_key, public_key_format)?;
                let pending = csr_config
                    .begin_signing(&public_key, env.into())
                    .context("failed to prepare CSR")?;
                let (signature, format) = external.require()?;
                let csr = match format {
                    SignatureFormat::Der => pending.finish_der(&signature),
                    SignatureFormat::Raw => pending.finish_raw(&signature),
                }
                .context("failed to complete CSR with the external signature")?;
                let csr_output = if pem {
                    csr.to_pem().context("failed to encode CSR as PEM")?
                } else {
                    csr.to_base64().context("failed to encode CSR as base64")?
                };
                write_or_print(generated_csr.as_deref(), &csr_output, "CSR")?;
                return Ok(ExitCode::SUCCESS);
            }
            if external.signature.is_some() {
                bail!("--signature requires --public-key");
            }
            let signer = fatoora_core::csr::SigningKey::generate();
            let csr = csr_config
                .build(&signer, env.into())
                .context("failed to generate CSR")?;

            let csr_output = if pem {
                csr.to_pem().context("failed to encode CSR as PEM")?
            } else {
                csr.to_base64().context("failed to encode CSR as base64")?
            };

            let key_output = if pem {
                signer
                    .to_pem()
                    .context("failed to encode private key as PEM")?
            } else {
                let der = signer
                    .to_der()
                    .context("failed to encode private key as DER")?;
                Base64::encode_string(&der)
            };

            write_or_print(generated_csr.as_deref(), &csr_output, "CSR")?;
            match private_key {
                Some(path) => write_private_key(&path, &key_output)
                    .with_context(|| format!("failed to write private key to {path}"))?,
                None => println!("{key_output}"),
            }
        }
        Commands::Sign {
            invoice,
            cert,
            key,
            external,
            cert_format,
            key_format,
            signed_invoice,
        } => {
            let xml = std::fs::read_to_string(&invoice)
                .with_context(|| format!("failed to read invoice file {invoice}"))?;

            let Some(key) = key else {
                let certificate = read_certificate(&cert, cert_format)?;
                let pending = fatoora_core::invoice::xml::begin_signing(&xml, &certificate)?;
                let (signature, format) = external.require()?;
                let signed_xml = match format {
                    SignatureFormat::Der => pending.finish_der(&signature),
                    SignatureFormat::Raw => pending.finish_raw(&signature),
                }?;
                write_or_print(signed_invoice.as_deref(), &signed_xml, "signed invoice")?;
                return Ok(ExitCode::SUCCESS);
            };
            let signer = match (cert_format, key_format) {
                (KeyFormat::Pem, KeyFormat::Pem) => {
                    let cert_pem = std::fs::read_to_string(&cert)
                        .context("failed to read cert file given with --cert")?;
                    let key_pem = std::fs::read_to_string(&key)
                        .with_context(|| format!("failed to read key file {key}"))?;
                    fatoora_core::invoice::sign::InvoiceSigner::from_pem(
                        cert_pem.trim(),
                        key_pem.trim(),
                    )?
                }
                (KeyFormat::Der, KeyFormat::Der) => {
                    let cert_der = std::fs::read(&cert)
                        .context("failed to read cert file given with --cert")?;
                    let key_der = std::fs::read(&key)
                        .with_context(|| format!("failed to read key file {key}"))?;
                    fatoora_core::invoice::sign::InvoiceSigner::from_der(&cert_der, &key_der)?
                }
                _ => {
                    bail!("mixed PEM/DER formats are not supported; use matching formats");
                }
            };

            let signed_xml = signer.sign_xml(&xml)?;
            write_or_print(signed_invoice.as_deref(), &signed_xml, "signed invoice")?;
        }
        Commands::Prehash {
            invoice,
            cert,
            cert_format,
            csr_config,
            public_key,
            public_key_format,
            env,
            format,
        } => {
            let prehash = match (invoice, cert, csr_config, public_key) {
                (Some(invoice), Some(cert), None, _) => {
                    let xml = std::fs::read_to_string(&invoice)
                        .with_context(|| format!("failed to read invoice file {invoice}"))?;
                    let certificate = read_certificate(&cert, cert_format)?;
                    *fatoora_core::invoice::xml::begin_signing(&xml, &certificate)?.prehash()
                }
                (None, _, Some(csr_config), Some(public_key)) => {
                    let public_key = read_public_key(&public_key, public_key_format)?;
                    *read_csr_config(&csr_config)?
                        .begin_signing(&public_key, env.into())
                        .context("failed to prepare CSR")?
                        .prehash()
                }
                _ => {
                    bail!("prehash needs --invoice with --cert, or --csr-config with --public-key")
                }
            };
            match format {
                PrehashFormat::Base64 => println!("{}", Base64::encode_string(&prehash)),
                PrehashFormat::Hex => {
                    println!(
                        "{}",
                        prehash
                            .iter()
                            .map(|b| format!("{b:02x}"))
                            .collect::<String>()
                    );
                }
                PrehashFormat::Raw => {
                    use std::io::Write;
                    let mut stdout = std::io::stdout().lock();
                    stdout.write_all(&prehash)?;
                    stdout.flush()?;
                }
            }
        }
        Commands::CertInfo {
            cert,
            credentials,
            cert_format,
            format,
        } => {
            let certificate = if let Some(path) = credentials {
                read_credentials_certificate(&path)?
            } else {
                // clap requires one of the two.
                read_certificate(&cert.context("--cert is required")?, cert_format)?
            };
            print_certificate(&certificate, format);
        }
        Commands::Validate {
            invoice,
            profile,
            format,
            previous_invoice_hash,
            evaluated_at,
        } => {
            return validate_command(
                &invoice,
                profile,
                format,
                previous_invoice_hash,
                evaluated_at,
            );
        }
        Commands::Qr {
            invoice,
            fail_on_signed,
        } => {
            let xml = std::fs::read_to_string(&invoice)
                .with_context(|| format!("failed to read invoice file {invoice}"))?;
            let qr = match SignedInvoice::from_xml(&xml) {
                Ok(signed) => {
                    if fail_on_signed {
                        bail!(
                            "invoice {invoice} is signed; refuse to regenerate QR when --fail-on-signed is set"
                        );
                    }
                    generate_signed_invoice_qr(&signed)?
                }
                Err(signed_parse_error) => {
                    let finalized = FinalizedInvoice::from_xml(&xml).with_context(|| {
                        format!(
                            "failed to parse invoice XML from {invoice}; signed parse error: {signed_parse_error}"
                        )
                    })?;
                    // A failed signed import must never fall back to regeneration.
                    let document = roxmltree::Document::parse(&xml).context("invalid XML")?;
                    let cac =
                        "urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2";
                    let cbc =
                        "urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2";
                    let has_qr = document.root_element().children().any(|n| {
                        n.has_tag_name((cac, "AdditionalDocumentReference"))
                            && n.children()
                                .any(|id| id.has_tag_name((cbc, "ID")) && id.text() == Some("QR"))
                            && n.descendants().any(|value| {
                                value.has_tag_name((cbc, "EmbeddedDocumentBinaryObject"))
                                    && value.text().is_some_and(|text| !text.trim().is_empty())
                            })
                    });
                    if has_qr
                        || document.descendants().any(|n| {
                            n.has_tag_name(("http://www.w3.org/2000/09/xmldsig#", "Signature"))
                        })
                    {
                        return Err(signed_parse_error).context("signed invoice integrity failed");
                    }
                    generate_finalized_invoice_qr(&finalized, &xml)?
                }
            };
            println!("{qr}");
        }
        Commands::QrRead { invoice } => {
            let xml = std::fs::read_to_string(&invoice)
                .with_context(|| format!("failed to read invoice file {invoice}"))?;
            let signed = SignedInvoice::from_xml(&xml)
                .with_context(|| format!("failed to parse signed invoice from {invoice}"))?;
            println!("{}", signed.qr_code());
        }
        Commands::GenerateHash { invoice } => {
            let xml = std::fs::read_to_string(&invoice)
                .with_context(|| format!("failed to read invoice file {invoice}"))?;
            let hash = compute_invoice_hash(&xml)
                .with_context(|| format!("failed to hash invoice XML from {invoice}"))?;
            println!("{hash}");
        }
        Commands::InvoiceRequest {
            invoice,
            api_request,
        } => {
            let xml = std::fs::read_to_string(&invoice)
                .with_context(|| format!("failed to read invoice file {invoice}"))?;
            let signed = SignedInvoice::from_xml(&xml)
                .with_context(|| format!("failed to parse signed invoice from {invoice}"))?;
            // The same JSON as the SDK sends, indented for reading.
            let payload: serde_json::Value = serde_json::from_str(&signed.to_submission_json())
                .context("failed to serialize invoice request")?;
            let output = format!("{payload:#}");

            write_or_print(api_request.as_deref(), &output, "request")?;
        }
    }

    Ok(ExitCode::SUCCESS)
}

impl ExternalSignature {
    fn require(&self) -> Result<(Vec<u8>, SignatureFormat)> {
        // clap enforces that --signature and --signature-format come together.
        let path = self
            .signature
            .as_deref()
            .context("--signature is required")?;
        let format = self
            .signature_format
            .context("--signature-format is required")?;
        let bytes =
            std::fs::read(path).with_context(|| format!("failed to read signature file {path}"))?;
        Ok((bytes, format))
    }
}

/// The error for wrong arguments of `cert-info`, without their values: someone may paste the
/// token or the secret there.
fn without_values(mut error: clap::Error) -> clap::Error {
    if std::env::args_os()
        .nth(1)
        .is_some_and(|command| command == "cert-info")
    {
        let hidden = || ContextValue::String("<value>".into());
        if error.get(ContextKind::InvalidValue).is_some() {
            error.insert(ContextKind::InvalidValue, hidden());
        }
        // An option starts with a hyphen, and helps to find the mistake.
        if matches!(error.get(ContextKind::InvalidArg), Some(ContextValue::String(argument)) if !argument.starts_with('-'))
        {
            error.insert(ContextKind::InvalidArg, hidden());
        }
    }
    error
}

fn read_csr_config(path: &str) -> Result<CsrProperties> {
    std::fs::read_to_string(path)
        .with_context(|| format!("failed to read CSR config from {path}"))?
        .parse::<CsrProperties>()
        .context("failed to parse CSR config")
}

/// The errors leave out the path: someone may paste the token in its place.
fn read_certificate(path: &str, format: KeyFormat) -> Result<Certificate> {
    let certificate = match format {
        KeyFormat::Pem => Certificate::from_pem(
            &std::fs::read_to_string(path).context("failed to read cert file given with --cert")?,
        ),
        KeyFormat::Der => Certificate::from_der(
            &std::fs::read(path).context("failed to read cert file given with --cert")?,
        ),
    };
    certificate.context("failed to parse certificate given with --cert")
}

/// The certificate in ZATCA's answer to a request for credentials, or to a renewal, which can
/// have the fields in a `value` object. Says so if it belongs to temporary credentials.
///
/// The errors leave out the path too: someone may paste the credentials in its place.
fn read_credentials_certificate(path: &str) -> Result<Certificate> {
    const TOKEN: &str = "binarySecurityToken";
    let json = std::fs::read_to_string(path).context("failed to read the --credentials file")?;
    let answer: serde_json::Value =
        serde_json::from_str(&json).context("the --credentials file is not valid JSON")?;
    let nested = answer
        .get("value")
        .filter(|value| value.get(TOKEN).is_some());
    if nested.is_some() && answer.get(TOKEN).is_some() {
        bail!("the --credentials file has two `binarySecurityToken` fields, which could disagree");
    }
    let credentials = nested.unwrap_or(&answer);
    let token = credentials
        .get(TOKEN)
        .and_then(|token| token.as_str())
        .context(
            "the --credentials file has no `binarySecurityToken`; it must be ZATCA's answer to a request for credentials",
        )?;
    let certificate = Certificate::from_binary_security_token(token)
        .context("failed to read the certificate in the --credentials file")?;
    // Also if the message is not beside the token.
    let provisional = [Some(&answer), answer.get("value")]
        .into_iter()
        .flatten()
        .any(|object| {
            object
                .get("dispositionMessage")
                .and_then(|text| text.as_str())
                == Some("NOT_COMPLIANT")
        });
    if provisional {
        eprintln!(
            "warning: this renewal answer is NOT_COMPLIANT, so it has the certificate of temporary compliance credentials. Only sign your sample invoices with it."
        );
    }
    Ok(certificate)
}

fn read_public_key(path: &str, format: KeyFormat) -> Result<PublicKey> {
    let key = match format {
        KeyFormat::Pem => PublicKey::from_spki_pem(
            &std::fs::read_to_string(path)
                .with_context(|| format!("failed to read public key file {path}"))?,
        ),
        KeyFormat::Der => PublicKey::from_spki_der(
            &std::fs::read(path)
                .with_context(|| format!("failed to read public key file {path}"))?,
        ),
    };
    key.with_context(|| format!("failed to parse public key {path}"))
}

fn write_or_print(path: Option<&str>, output: &str, what: &str) -> Result<()> {
    if let Some(path) = path {
        std::fs::write(path, output.as_bytes())
            .with_context(|| format!("failed to write {what} to {path}"))?;
    } else {
        println!("{output}");
    }
    Ok(())
}

/// Only the owner can read the file. On Windows it has the permissions of its folder.
fn write_private_key(path: &str, key: &str) -> std::io::Result<()> {
    use std::io::Write;
    let mut options = std::fs::OpenOptions::new();
    // Not emptied yet: a file of another user stays as it is if its permissions cannot change.
    options.write(true).create(true).truncate(false);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(path)?;
    if file.metadata()?.is_file() {
        // The mode above is only for a new file.
        #[cfg(unix)]
        file.set_permissions(std::os::unix::fs::PermissionsExt::from_mode(0o600))?;
        file.set_len(0)?;
    }
    file.write_all(key.as_bytes())
}

fn print_certificate(certificate: &Certificate, format: CertificateOutput) {
    let standard = certificate.permits_standard_invoices();
    let simplified = certificate.permits_simplified_invoices();
    let utc = |time: fatoora_core::Timestamp| time.to_utc_string().replace('Z', "+00:00");
    let (not_before, not_after) = (utc(certificate.not_before()), utc(certificate.not_after()));
    match format {
        CertificateOutput::Pem => print!("{}", certificate.to_pem()),
        CertificateOutput::Json => println!(
            "{}",
            json!({
                "subject": certificate.subject(),
                "issuer": certificate.issuer(),
                "serial_number": certificate.serial_number(),
                "not_before": not_before,
                "not_after": not_after,
                "vat_number": certificate.vat_number().map(|vat| vat.as_str()),
                "invoice_types": certificate.invoice_types(),
                "permits_standard_invoices": standard,
                "permits_simplified_invoices": simplified,
            })
        ),
        CertificateOutput::Text => {
            println!("Subject:       {}", certificate.subject());
            println!("Issuer:        {}", certificate.issuer());
            println!("Serial number: {}", certificate.serial_number());
            println!("Not before:    {not_before}");
            println!("Not after:     {not_after}");
            let vat = certificate
                .vat_number()
                .map_or("(absent)", |vat| vat.as_str());
            println!("VAT number:    {vat}");
            let types = certificate.invoice_types().unwrap_or("(absent)");
            println!("Invoice types: {types} (standard: {standard}, simplified: {simplified})");
        }
    }
}

fn validate_command(
    invoice: &str,
    profile: ValidationProfile,
    format: ValidationFormat,
    previous_invoice_hash: Option<String>,
    evaluated_at: Option<String>,
) -> Result<ExitCode> {
    let validator = Validator::new();
    if profile == ValidationProfile::Xsd {
        if previous_invoice_hash.is_some() || evaluated_at.is_some() {
            return Ok(validation_input_failure(
                format,
                "invalid_options",
                "--previous-invoice-hash and --evaluated-at require --profile zatca",
            ));
        }
        if format == ValidationFormat::Text {
            // Keep the existing default command's output and failure behavior.
            let xml = std::fs::read_to_string(invoice)
                .with_context(|| format!("failed to read invoice file {invoice}"))?;
            validator
                .validate_xml(&xml)
                .map_err(|error| anyhow::anyhow!("XML validation failed: {error}"))?;
            println!("OK");
            return Ok(ExitCode::SUCCESS);
        }
        let xml = match std::fs::read_to_string(invoice) {
            Ok(xml) => xml,
            Err(error) => {
                return Ok(validation_input_failure(
                    format,
                    "io",
                    &format!("failed to read invoice file {invoice}: {error}"),
                ));
            }
        };
        return Ok(match validator.validate_xml_report(&xml) {
            Ok(report) => {
                let code = if report.has_errors() { 2 } else { 0 };
                println!("{}", json!(report));
                ExitCode::from(code)
            }
            Err(error) => {
                println!("{}", fatoora_core::Error::from(error).details_json());
                ExitCode::from(3)
            }
        });
    }

    let previous_invoice_hash = match previous_invoice_hash.map(InvoiceHash::parse).transpose() {
        Ok(hash) => hash,
        Err(error) => {
            return Ok(validation_input_failure(
                format,
                "invalid_options",
                &format!("invalid validation context: previous_invoice_hash: {error}"),
            ));
        }
    };
    let mut options: ZatcaValidationOptions = match serde_json::from_value(json!({
        "evaluated_at": evaluated_at,
    })) {
        Ok(options) => options,
        Err(error) => {
            return Ok(validation_input_failure(
                format,
                "invalid_options",
                &format!("invalid validation context: {error}"),
            ));
        }
    };
    options.previous_invoice_hash = previous_invoice_hash;
    let xml = match read_zatca_xml(invoice) {
        Ok(xml) => xml,
        Err(error) => {
            return Ok(validation_input_failure(
                format,
                "io",
                &format!("failed to read invoice file {invoice}: {error}"),
            ));
        }
    };
    Ok(match validator.validate_zatca(&xml, &options) {
        Ok(report) => {
            // A rejected stage can leave later stages unrun. Preserve rejection
            // as the primary outcome instead of reporting mere incompleteness.
            let (code, outcome) = if report.has_errors() {
                (2, "rejected")
            } else if !report.is_complete() {
                (4, "incomplete")
            } else {
                (0, "valid")
            };
            match format {
                ValidationFormat::Json => println!("{}", json!(report)),
                ValidationFormat::Text => {
                    println!("Validation: {outcome}");
                    print_zatca_report(&report);
                }
            }
            ExitCode::from(code)
        }
        Err(error) => {
            match format {
                ValidationFormat::Json => println!("{}", json!(error)),
                ValidationFormat::Text => {
                    println!("Validation: execution_failed");
                    print_zatca_report(&error.report);
                    eprintln!("{}", error.message);
                    if let Some(site) = &error.assertion_site {
                        eprintln!("Assertion: {site}");
                    }
                    if let Some(location) = &error.location {
                        eprintln!("Location: {}", validation_location(location));
                    }
                }
            }
            ExitCode::from(3)
        }
    })
}

fn read_zatca_xml(path: &str) -> std::io::Result<String> {
    const XML_INPUT_LIMIT: usize = 8 * 1024 * 1024;
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take((XML_INPUT_LIMIT + 1) as u64)
        .read_to_end(&mut bytes)?;
    match String::from_utf8(bytes) {
        Ok(xml) => Ok(xml),
        // The final byte can split a UTF-8 character. Preserve an over-limit
        // length so the core returns its capacity error and partial report.
        Err(error) if error.as_bytes().len() > XML_INPUT_LIMIT => {
            Ok(String::from_utf8_lossy(error.as_bytes()).into_owned())
        }
        Err(error) => Err(std::io::Error::new(std::io::ErrorKind::InvalidData, error)),
    }
}

fn validation_input_failure(format: ValidationFormat, kind: &str, message: &str) -> ExitCode {
    match format {
        ValidationFormat::Json => println!(
            "{}",
            json!({
                "type": "cli_validation_execution", "kind": kind, "message": message,
            })
        ),
        ValidationFormat::Text => eprintln!("{message}"),
    }
    ExitCode::from(3)
}

fn print_zatca_report(report: &ZatcaValidationReport) {
    println!("Profile: {}", report.profile);
    println!("Evaluated at: {}", report.evaluated_at);
    for stage in &report.stages {
        println!(
            "{}: {}",
            validation_stage(stage.stage),
            validation_stage_status(stage.status)
        );
        for finding in &stage.findings {
            print_validation_finding(&finding.finding);
        }
    }
}

fn validation_stage(stage: ZatcaStage) -> &'static str {
    match stage {
        ZatcaStage::Xsd => "xsd",
        ZatcaStage::Cen => "cen",
        ZatcaStage::Ksa => "ksa",
        ZatcaStage::Signature => "signature",
        ZatcaStage::Qr => "qr",
        ZatcaStage::PreviousInvoiceHash => "previous_invoice_hash",
        _ => "unknown",
    }
}

fn validation_stage_status(status: ZatcaStageStatus) -> &'static str {
    match status {
        ZatcaStageStatus::NotRun => "not_run",
        ZatcaStageStatus::Completed => "completed",
        ZatcaStageStatus::NotApplicable => "not_applicable",
        ZatcaStageStatus::ContextRequired => "context_required",
        ZatcaStageStatus::EvaluationFailed => "evaluation_failed",
        _ => "unknown",
    }
}

fn print_validation_finding(finding: &ValidationFinding) {
    let severity = match finding.severity {
        Severity::Warning => "warning",
        Severity::Error => "error",
    };
    let location = finding
        .location
        .as_ref()
        .map(|location| format!(" at {}", validation_location(location)))
        .unwrap_or_default();
    println!(
        "  {severity} {}{location}: {}",
        finding.code, finding.message
    );
}

fn validation_location(location: &ValidationLocation) -> String {
    match location {
        ValidationLocation::Field(field) => field.clone(),
        ValidationLocation::XPath(xpath) => xpath.clone(),
        ValidationLocation::Xml { line, column } => match column {
            Some(column) => format!("line {line}, column {column}"),
            None => format!("line {line}"),
        },
        _ => format!("{location:?}"),
    }
}

fn generate_finalized_invoice_qr(invoice: &FinalizedInvoice, xml: &str) -> Result<String> {
    build_qr_payload(invoice.data(), xml)
}

fn generate_signed_invoice_qr(invoice: &SignedInvoice) -> Result<String> {
    Ok(invoice.qr_code().to_owned())
}

fn build_qr_payload(data: &fatoora_core::invoice::InvoiceData, xml: &str) -> Result<String> {
    let seller_name = data.seller().name();
    if seller_name.is_empty() {
        bail!("seller legal name is missing");
    }
    let seller_vat = data
        .seller()
        .vat_id()
        .map(|vat| vat.as_str().trim())
        .filter(|vat| !vat.is_empty())
        .ok_or_else(|| anyhow::anyhow!("seller VAT ID is missing"))?;

    let doc = roxmltree::Document::parse(xml).context("invalid XML")?;
    let root = doc.root_element();
    let cbc = "urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2";
    let cac = "urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2";
    let money = root
        .children()
        .find(|n| n.has_tag_name((cac, "LegalMonetaryTotal")))
        .context("missing monetary total")?;
    let value = |node: roxmltree::Node<'_, '_>, local| -> Result<String> {
        let field = node
            .children()
            .find(|n| n.has_tag_name((cbc, local)))
            .context("missing QR field")?;
        let text: String = field
            .descendants()
            .filter_map(|n| n.is_text().then(|| n.text()).flatten())
            .collect();
        Ok(text.trim_matches([' ', '\t', '\r', '\n']).to_owned())
    };
    let timestamp = format!(
        "{}T{}",
        value(root, "IssueDate")?,
        value(root, "IssueTime")?
    );
    let total_with_vat = value(money, "PayableAmount")?;
    let currency = value(root, "DocumentCurrencyCode")?;
    let tax = root
        .children()
        .find(|n| {
            n.has_tag_name((cac, "TaxTotal"))
                && n.children().any(|a| {
                    a.has_tag_name((cbc, "TaxAmount"))
                        && a.attribute("currencyID") == Some(currency.as_str())
                })
        })
        .context("missing invoice-currency tax total")?;
    let total_vat = value(tax, "TaxAmount")?;

    let mut tlv = Vec::new();
    push_tlv_field(&mut tlv, 1, seller_name.as_bytes())?;
    push_tlv_field(&mut tlv, 2, seller_vat.as_bytes())?;
    push_tlv_field(&mut tlv, 3, timestamp.as_bytes())?;
    push_tlv_field(&mut tlv, 4, total_with_vat.as_bytes())?;
    push_tlv_field(&mut tlv, 5, total_vat.as_bytes())?;

    let encoded = Base64::encode_string(&tlv);
    if encoded.len() > 700 {
        bail!(
            "QR code payload exceeds 700 characters once base64 encoded (len={})",
            encoded.len()
        );
    }
    Ok(encoded)
}

fn push_tlv_field(buffer: &mut Vec<u8>, tag: u8, value: &[u8]) -> Result<()> {
    if value.len() > u8::MAX as usize {
        bail!("TLV field {tag} exceeds 255 bytes (len={})", value.len());
    }
    buffer.push(tag);
    buffer.push(value.len() as u8);
    buffer.extend_from_slice(value);
    Ok(())
}
