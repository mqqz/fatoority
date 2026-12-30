use base64ct::{Base64, Encoding};
use fatoora_core::invoice::SignedInvoice;
use std::path::{Path, PathBuf};
use std::process::Command;

fn cli_exe() -> &'static str {
    env!("CARGO_BIN_EXE_fatoora")
}

fn csr_config_fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("fatoora-core")
        .join("tests")
        .join("fixtures")
        .join("csr-configs")
        .join("csr-config-example-EN.properties")
}

fn signed_invoice_fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("fatoora-core")
        .join("tests")
        .join("fixtures")
        .join("invoices")
        .join("sample-simplified-invoice.xml")
}

fn finalized_invoice_without_qr_fixture() -> PathBuf {
    let signed_xml =
        std::fs::read_to_string(signed_invoice_fixture()).expect("read signed fixture");
    let finalized_xml = strip_qr_reference(&signed_xml);
    let output = unique_temp_path("finalized-no-qr");
    std::fs::write(&output, finalized_xml.as_bytes()).expect("write finalized fixture");
    output
}

/// The clock alone can give two tests the same name, and the process ID alone can be used again.
fn unique_temp_path(prefix: &str) -> PathBuf {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let next = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    std::env::temp_dir().join(format!("{prefix}-{}-{nonce}-{next}", std::process::id()))
}

fn strip_qr_reference(xml: &str) -> String {
    let marker = "<cbc:ID>QR</cbc:ID>";
    let qr_index = xml.find(marker).expect("QR marker in fixture");
    let start = xml[..qr_index]
        .rfind("<cac:AdditionalDocumentReference>")
        .expect("start of QR additional document reference");
    let end_tag = "</cac:AdditionalDocumentReference>";
    let end = xml[qr_index..]
        .find(end_tag)
        .map(|offset| qr_index + offset + end_tag.len())
        .expect("end of QR additional document reference");
    let mut output = String::with_capacity(xml.len());
    output.push_str(&xml[..start]);
    output.push_str(&xml[end..]);
    let doc = roxmltree::Document::parse(&output).unwrap();
    let range = doc
        .root_element()
        .children()
        .find(|n| {
            n.has_tag_name((
                "urn:oasis:names:specification:ubl:schema:xsd:CommonExtensionComponents-2",
                "UBLExtensions",
            ))
        })
        .map(|n| n.range());
    if let Some(range) = range {
        output.replace_range(range, "");
    }
    output
}

fn decode_tlv(payload_b64: &str) -> Vec<(u8, Vec<u8>)> {
    let bytes = Base64::decode_vec(payload_b64.trim()).expect("decode qr base64");
    let mut out = Vec::new();
    let mut i = 0usize;
    while i + 2 <= bytes.len() {
        let tag = bytes[i];
        let len = bytes[i + 1] as usize;
        i += 2;
        let end = i + len;
        assert!(end <= bytes.len(), "invalid TLV length");
        out.push((tag, bytes[i..end].to_vec()));
        i = end;
    }
    assert_eq!(i, bytes.len(), "trailing bytes in TLV payload");
    out
}

fn cert_fixture_base64() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("fatoora-core")
        .join("tests")
        .join("fixtures")
        .join("certs")
        .join("zatca_cert_b64.txt")
}

fn key_fixture_der() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("fatoora-core")
        .join("tests")
        .join("fixtures")
        .join("pkeys")
        .join("test_zatca_pkey.der")
}

#[test]
fn csr_command_writes_outputs() {
    let csr_path = unique_temp_path("csr");
    let key_path = unique_temp_path("key");
    let output = Command::new(cli_exe())
        .args([
            "csr",
            "--csr-config",
            csr_config_fixture().to_str().unwrap(),
            "--generated-csr",
            csr_path.to_str().unwrap(),
            "--private-key",
            key_path.to_str().unwrap(),
            "--pem",
        ])
        .output()
        .expect("run csr command");

    assert!(
        output.status.success(),
        "csr command failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(csr_path.exists(), "CSR output not written");
    assert!(key_path.exists(), "key output not written");

    let csr_contents = std::fs::read_to_string(&csr_path).expect("read csr");
    let key_contents = std::fs::read_to_string(&key_path).expect("read key");
    assert!(!csr_contents.trim().is_empty());
    assert!(!key_contents.trim().is_empty());

    let _ = std::fs::remove_file(csr_path);
    let _ = std::fs::remove_file(key_path);
}

#[test]
fn validate_command_reports_ok() {
    let fixture = signed_invoice_fixture();
    let output = Command::new(cli_exe())
        .args(["validate", "--invoice", fixture.to_str().unwrap()])
        .output()
        .expect("run validate command");

    assert!(
        output.status.success(),
        "validate command failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("OK"));
}

#[test]
fn sign_command_outputs_signed_invoice() {
    let fixture = signed_invoice_fixture();
    let key_path = unique_temp_path("sign-key");
    let cert_path = unique_temp_path("sign-cert");
    let signed_path = unique_temp_path("signed-invoice");
    let cert_b64 = std::fs::read_to_string(cert_fixture_base64()).expect("read cert b64");
    let inner_b64 = Base64::decode_vec(cert_b64.trim()).expect("decode cert wrapper");
    let inner_b64_str = std::str::from_utf8(&inner_b64).expect("decode cert inner b64");
    let cert_der = Base64::decode_vec(inner_b64_str.trim()).expect("decode cert der");
    let key_der = std::fs::read(key_fixture_der()).expect("read key der");
    std::fs::write(&key_path, &key_der).expect("write key");
    std::fs::write(&cert_path, &cert_der).expect("write cert");

    let output = Command::new(cli_exe())
        .args([
            "sign",
            "--invoice",
            fixture.to_str().unwrap(),
            "--cert",
            cert_path.to_str().unwrap(),
            "--key",
            key_path.to_str().unwrap(),
            "--cert-format",
            "der",
            "--key-format",
            "der",
            "--signed-invoice",
            signed_path.to_str().unwrap(),
        ])
        .output()
        .expect("run sign command");

    assert!(
        output.status.success(),
        "sign command failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let signed_xml = std::fs::read_to_string(&signed_path).expect("read signed invoice");
    assert!(signed_xml.contains("<ds:Signature"));

    let _ = std::fs::remove_file(key_path);
    let _ = std::fs::remove_file(cert_path);
    let _ = std::fs::remove_file(signed_path);
}

#[test]
fn qr_command_generates_payload_for_signed_invoice() {
    let fixture = signed_invoice_fixture();
    let output = Command::new(cli_exe())
        .args(["qr", "--invoice"])
        .arg(&fixture)
        .output()
        .expect("run qr command");

    assert!(
        output.status.success(),
        "qr command failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let payload = String::from_utf8_lossy(&output.stdout);
    assert!(!payload.trim().is_empty(), "expected non-empty QR payload");

    let read_output = Command::new(cli_exe())
        .args(["qr-read", "--invoice"])
        .arg(&fixture)
        .output()
        .expect("run qr-read command");
    assert!(
        read_output.status.success(),
        "qr-read command failed: {}",
        String::from_utf8_lossy(&read_output.stderr)
    );
    let read_payload = String::from_utf8_lossy(&read_output.stdout);
    assert_eq!(payload.trim(), read_payload.trim());
}

#[test]
fn qr_command_generates_payload_for_finalized_invoice() {
    let fixture = finalized_invoice_without_qr_fixture();
    let output = Command::new(cli_exe())
        .args(["qr", "--invoice"])
        .arg(&fixture)
        .output()
        .expect("run qr command");

    assert!(
        output.status.success(),
        "qr command failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let payload = String::from_utf8_lossy(&output.stdout);
    assert!(!payload.trim().is_empty(), "expected non-empty QR payload");
    let tlv = decode_tlv(&payload);
    let tags: Vec<u8> = tlv.iter().map(|(tag, _)| *tag).collect();
    assert_eq!(
        tags,
        vec![1, 2, 3, 4, 5],
        "finalized QR should include tags 1..5 only"
    );

    let _ = std::fs::remove_file(fixture);
}

#[test]
fn qr_command_uses_payable_amount_for_signed_and_unsigned_invoices() {
    use fatoora_core::invoice::{FinalizedInvoice, sign::InvoiceSigner};
    let root =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../fatoora-core/tests/fixtures/sdk-parity");
    let signer = InvoiceSigner::from_der(
        &std::fs::read(root.join("credentials/certificate.der")).unwrap(),
        &std::fs::read(root.join("credentials/private-key.der")).unwrap(),
    )
    .unwrap();
    let original = std::fs::read_to_string(root.join("cases/payable-rounding/input.xml")).unwrap();
    for (prepaid, rounding, payable) in [
        ("0", "0.00", "1000.01"),
        ("0", "-0.01", "1000.00"),
        ("0", "0.01", "1000.02"),
        ("100.00", "0.00", "900.01"),
        ("100.00", "-0.01", "900.00"),
    ] {
        let input = original
            .replace(
                ">0</cbc:PrepaidAmount>",
                &format!(">{prepaid}</cbc:PrepaidAmount>"),
            )
            .replace(
                ">-0.01</cbc:PayableRoundingAmount>",
                &format!(">{rounding}</cbc:PayableRoundingAmount>"),
            )
            .replace(
                ">1000.00</cbc:PayableAmount>",
                &format!(">{payable}</cbc:PayableAmount>"),
            );
        let invoice = FinalizedInvoice::from_xml(&input).unwrap();
        let unsigned = invoice.to_xml().unwrap();
        assert!(SignedInvoice::from_xml(&unsigned).is_err());
        let signed = invoice.sign(&signer).unwrap();
        assert!(SignedInvoice::from_xml(signed.xml()).is_ok());
        for (xml, expected_tags) in [
            (unsigned.as_str(), 5),
            (
                signed.xml(),
                if signed.data().invoice_type().is_simplified() {
                    9
                } else {
                    8
                },
            ),
        ] {
            let path = unique_temp_path("qr-payable");
            std::fs::write(&path, xml).unwrap();
            let output = Command::new(cli_exe())
                .args(["qr", "--invoice"])
                .arg(&path)
                .output()
                .expect("run qr command");
            std::fs::remove_file(&path).unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
            let tags = decode_tlv(&String::from_utf8(output.stdout).unwrap());
            assert_eq!(tags.len(), expected_tags);
            assert_eq!(
                tags.iter().find(|(tag, _)| *tag == 4).unwrap().1,
                payable.as_bytes(),
                "tag 4 with prepaid={prepaid}, rounding={rounding}, tags={expected_tags}"
            );
        }
    }
}

#[test]
fn qr_command_can_fail_on_signed_invoice() {
    let fixture = signed_invoice_fixture();
    let output = Command::new(cli_exe())
        .args(["qr", "--invoice"])
        .arg(&fixture)
        .arg("--fail-on-signed")
        .output()
        .expect("run qr command");

    assert!(!output.status.success(), "expected command to fail");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("is signed"),
        "expected signed-invoice failure message, got: {stderr}"
    );
}

#[test]
fn qr_read_command_outputs_existing_payload() {
    let fixture = signed_invoice_fixture();
    let output = Command::new(cli_exe())
        .args(["qr-read", "--invoice"])
        .arg(&fixture)
        .output()
        .expect("run qr-read command");

    assert!(
        output.status.success(),
        "qr-read command failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let payload = String::from_utf8_lossy(&output.stdout);
    assert!(!payload.trim().is_empty(), "expected non-empty QR payload");
}

#[test]
fn qr_read_command_fails_for_finalized_invoice() {
    let fixture = finalized_invoice_without_qr_fixture();
    let output = Command::new(cli_exe())
        .args(["qr-read", "--invoice"])
        .arg(&fixture)
        .output()
        .expect("run qr-read command");

    assert!(!output.status.success(), "expected qr-read to fail");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("failed to parse signed invoice"),
        "expected signed-parse error, got: {stderr}"
    );

    let _ = std::fs::remove_file(fixture);
}

#[test]
fn qr_command_fail_on_signed_does_not_block_finalized_invoice() {
    let fixture = finalized_invoice_without_qr_fixture();
    let output = Command::new(cli_exe())
        .args(["qr", "--invoice"])
        .arg(&fixture)
        .arg("--fail-on-signed")
        .output()
        .expect("run qr command");

    assert!(
        output.status.success(),
        "expected finalized invoice to pass with --fail-on-signed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let payload = String::from_utf8_lossy(&output.stdout);
    assert!(!payload.trim().is_empty(), "expected non-empty QR payload");

    let _ = std::fs::remove_file(fixture);
}

#[test]
fn generate_hash_outputs_expected() {
    let fixture = signed_invoice_fixture();
    let xml = std::fs::read_to_string(&fixture).expect("read fixture");
    let signed = SignedInvoice::from_xml(&xml).expect("parse signed invoice");
    let expected = signed.compute_invoice_hash().expect("compute hash");

    let output = Command::new(cli_exe())
        .args(["generate-hash", "--invoice"])
        .arg(&fixture)
        .output()
        .expect("run generate-hash command");

    assert!(
        output.status.success(),
        "generate-hash failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let actual = String::from_utf8_lossy(&output.stdout);
    assert_eq!(actual.trim(), expected.as_str());
}

#[test]
fn invoice_request_emits_json_payload() {
    let fixture = signed_invoice_fixture();
    let xml = std::fs::read_to_string(&fixture).expect("read xml");
    let signed = SignedInvoice::from_xml(&xml).expect("parse signed invoice");

    let output = Command::new(cli_exe())
        .args(["invoice-request", "--invoice"])
        .arg(&fixture)
        .output()
        .expect("run invoice-request command");

    assert!(
        output.status.success(),
        "invoice-request failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let payload =
        serde_json::from_slice::<serde_json::Value>(&output.stdout).expect("parse json output");
    assert_eq!(
        payload.get("invoiceHash").and_then(|v| v.as_str()),
        Some(signed.invoice_hash().as_str())
    );
    assert_eq!(
        payload.get("uuid").and_then(|v| v.as_str()),
        Some(signed.uuid().as_str())
    );
    let expected_invoice = signed.to_xml_base64();
    assert_eq!(
        payload.get("invoice").and_then(|v| v.as_str()),
        Some(expected_invoice.as_str())
    );

    // The same body as the SDK sends, and the SDK reads it back.
    let sent: serde_json::Value = serde_json::from_str(&signed.to_submission_json()).unwrap();
    assert_eq!(payload, sent);
    let output = String::from_utf8(output.stdout).unwrap();
    let restored = SignedInvoice::from_submission_json(&output).unwrap();
    assert_eq!(restored.xml(), xml);
}

const PREVIOUS_HASH: &str =
    "NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==";
const EVALUATED_AT: &str = "2026-09-23T12:00:00+03:00";

fn standard_invoice_fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../fatoora-core/tests/fixtures/sdk-parity/cases/standard-invoice/input.xml")
}

fn validate_zatca(path: &std::path::Path, extra: &[&str]) -> std::process::Output {
    Command::new(cli_exe())
        .args([
            "validate",
            "--profile",
            "zatca",
            "--format",
            "json",
            "--invoice",
        ])
        .arg(path)
        .args(["--evaluated-at", EVALUATED_AT])
        .args(extra)
        .output()
        .expect("run ZATCA validation command")
}

fn validation_json(output: &std::process::Output, expected_exit: i32) -> serde_json::Value {
    assert_eq!(
        output.status.code(),
        Some(expected_exit),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("stdout must contain exactly one JSON value")
}

#[test]
fn zatca_cli_distinguishes_valid_incomplete_and_rejected_results() {
    let fixture = standard_invoice_fixture();
    let valid = validation_json(
        &validate_zatca(&fixture, &["--previous-invoice-hash", PREVIOUS_HASH]),
        0,
    );
    assert_eq!(valid["profile"], "zatca-sdk-238-R3.4.8");
    assert_eq!(valid["evaluated_at"], EVALUATED_AT);
    assert_eq!(valid["is_valid"], true);
    assert_eq!(
        valid["stages"][1]["evaluated_assertions"]
            .as_array()
            .unwrap()
            .len(),
        105
    );
    assert_eq!(
        valid["stages"][2]["evaluated_assertions"]
            .as_array()
            .unwrap()
            .len(),
        152
    );
    assert_eq!(valid["stages"][3]["status"], "not_applicable");
    assert_eq!(valid["stages"][5]["status"], "completed");

    let incomplete = validation_json(&validate_zatca(&fixture, &[]), 4);
    assert_eq!(incomplete["stages"][5]["status"], "context_required");
    assert_eq!(incomplete["is_complete"], false);
    assert_eq!(incomplete["has_errors"], false);

    let rejected = validation_json(
        &validate_zatca(
            &fixture,
            &[
                "--previous-invoice-hash",
                "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
            ],
        ),
        2,
    );
    assert_eq!(rejected["stages"][5]["status"], "completed");
    assert_eq!(rejected["is_valid"], false);
    assert_eq!(rejected["has_errors"], true);
    assert!(
        rejected["stages"][5]["findings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|finding| finding["severity"] == "error")
    );
}

#[test]
fn zatca_cli_schema_rejection_precedes_incomplete_status_and_retains_findings() {
    let path = unique_temp_path("schema-rejected");
    std::fs::write(&path, "<not-an-invoice/>").unwrap();
    let output = validate_zatca(&path, &[]);
    std::fs::remove_file(&path).unwrap();
    let report = validation_json(&output, 2);
    assert_eq!(report["stages"][0]["status"], "completed");
    assert_eq!(report["stages"][0]["findings"][0]["code"], "XSD_INVALID");
    assert_eq!(report["stages"][1]["status"], "not_run");
}

#[test]
fn zatca_cli_execution_failures_serialize_the_partial_report() {
    let path = unique_temp_path("malformed-validation");
    std::fs::write(&path, "<Invoice").unwrap();
    let output = validate_zatca(&path, &[]);
    std::fs::remove_file(&path).unwrap();
    let error = validation_json(&output, 3);
    assert_eq!(error["kind"], "invalid_xml");
    assert_eq!(error["report"]["stages"][0]["status"], "not_run");

    let xml = std::fs::read_to_string(standard_invoice_fixture()).unwrap();
    let changed = xml.replacen(
        "150</cbc:PriceAmount>",
        "150</cbc:PriceAmount><cbc:BaseQuantity>0</cbc:BaseQuantity>",
        1,
    );
    assert_ne!(changed, xml);
    let path = unique_temp_path("rule-execution-validation");
    std::fs::write(&path, changed).unwrap();
    let output = validate_zatca(&path, &[]);
    std::fs::remove_file(&path).unwrap();
    let error = validation_json(&output, 3);
    assert_eq!(error["kind"], "rule_evaluation");
    assert_eq!(error["stage"], "ksa");
    assert_eq!(error["assertion_site"], "ksa:142:BR-KSA-EN16931-11");
    assert_eq!(error["report"]["stages"][1]["status"], "completed");
    assert_eq!(error["report"]["stages"][2]["status"], "evaluation_failed");
}

#[test]
fn zatca_cli_reports_file_and_option_errors_without_inventing_a_report() {
    let missing = unique_temp_path("absent-validation-file");
    let error = validation_json(&validate_zatca(&missing, &[]), 3);
    assert_eq!(error["kind"], "io");
    assert!(error.get("report").is_none());
    let output = Command::new(cli_exe())
        .args(["validate", "--profile=zatca", "--format=json", "--invoice"])
        .arg(&missing)
        .args(["--evaluated-at", "invalid-time"])
        .output()
        .unwrap();
    let error = validation_json(&output, 3);
    assert_eq!(error["kind"], "invalid_options");
    assert!(error.get("report").is_none());
    let invalid_hash = validation_json(
        &validate_zatca(
            &standard_invoice_fixture(),
            &["--previous-invoice-hash", "bad"],
        ),
        3,
    );
    assert_eq!(invalid_hash["kind"], "invalid_context");
    assert!(invalid_hash.get("report").is_some());
    let blank_hash = validation_json(
        &validate_zatca(
            &standard_invoice_fixture(),
            &["--previous-invoice-hash", " "],
        ),
        3,
    );
    assert_eq!(blank_hash["kind"], "invalid_options");
    assert!(
        blank_hash["message"]
            .as_str()
            .unwrap()
            .starts_with("invalid validation context: previous_invoice_hash")
    );
    assert!(blank_hash.get("report").is_none());
}

#[test]
fn validation_usage_errors_keep_clap_diagnostics_and_exit_code() {
    for arguments in [
        vec!["--unrecognized-option"],
        vec!["--previous-invoice-hash"],
    ] {
        let output = Command::new(cli_exe())
            .args(["validate", "--profile=zatca", "--format=json", "--invoice"])
            .arg(standard_invoice_fixture())
            .args(arguments)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }
}

#[test]
fn xsd_cli_json_is_schema_only_and_rejects_zatca_context_flags() {
    let output = Command::new(cli_exe())
        .args(["validate", "--format", "json", "--invoice"])
        .arg(standard_invoice_fixture())
        .output()
        .unwrap();
    let report = validation_json(&output, 0);
    assert_eq!(report["layers_checked"], serde_json::json!(["xsd"]));
    assert_eq!(report["issues"], serde_json::json!([]));
    for (flag, value) in [
        ("--evaluated-at", EVALUATED_AT),
        ("--previous-invoice-hash", PREVIOUS_HASH),
    ] {
        let output = Command::new(cli_exe())
            .args(["validate", "--format", "json", "--invoice"])
            .arg(standard_invoice_fixture())
            .args([flag, value])
            .output()
            .unwrap();
        let error = validation_json(&output, 3);
        assert_eq!(error["kind"], "invalid_options");
        assert!(
            error["message"]
                .as_str()
                .unwrap()
                .contains("--profile zatca")
        );
    }
}

#[test]
fn xsd_cli_preserves_default_text_failure_and_returns_json_findings_on_request() {
    let path = unique_temp_path("xsd-cli-invalid");
    std::fs::write(&path, "<not-an-invoice/>").unwrap();
    let legacy = Command::new(cli_exe())
        .args(["validate", "--invoice"])
        .arg(&path)
        .output()
        .unwrap();
    let structured = Command::new(cli_exe())
        .args(["validate", "--format", "json", "--invoice"])
        .arg(&path)
        .output()
        .unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(legacy.status.code(), Some(1));
    assert!(legacy.stdout.is_empty());
    assert!(String::from_utf8_lossy(&legacy.stderr).contains("XML validation failed"));
    let report = validation_json(&structured, 2);
    assert_eq!(report["layers_checked"], serde_json::json!(["xsd"]));
    assert_eq!(report["issues"][0]["code"], "XSD_INVALID");
}

#[test]
fn zatca_cli_text_names_profile_stages_and_finding_locations() {
    let output = Command::new(cli_exe())
        .args(["validate", "--profile", "zatca", "--invoice"])
        .arg(standard_invoice_fixture())
        .args([
            "--evaluated-at",
            EVALUATED_AT,
            "--previous-invoice-hash",
            PREVIOUS_HASH,
        ])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("zatca-sdk-238-R3.4.8"));
    assert!(text.contains("ksa: completed"));
    assert!(text.contains("signature: not_applicable"));
    assert!(text.contains("warning BR-"));
    assert!(text.contains("local-name()"));
}

#[test]
fn zatca_cli_bounds_file_reads_and_preserves_capacity_reports() {
    use std::io::{Seek, SeekFrom, Write};
    for multibyte in [false, true] {
        let path = unique_temp_path("zatca-capacity");
        let mut file = std::fs::File::create(&path).unwrap();
        file.set_len(256 * 1024 * 1024).unwrap();
        if multibyte {
            file.seek(SeekFrom::Start(8 * 1024 * 1024)).unwrap();
            file.write_all("€".as_bytes()).unwrap();
        }
        drop(file);
        let result = validation_json(&validate_zatca(&path, &[]), 3);
        assert_eq!(result["kind"], "capacity_exceeded");
        assert_eq!(result["report"]["is_valid"], false);
        assert!(
            result["report"]["stages"]
                .as_array()
                .unwrap()
                .iter()
                .all(|stage| stage["status"] == "not_run")
        );
        std::fs::remove_file(path).unwrap();
    }
}

#[test]
fn sign_pem_stdout_preserves_invoice_hash_and_rejects_mixed_formats() {
    let corpus =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../fatoora-core/tests/fixtures/sdk-parity");
    let cert_der = std::fs::read(corpus.join("credentials/certificate.der")).unwrap();
    let key_der = std::fs::read(corpus.join("credentials/private-key.der")).unwrap();
    let signer = fatoora_core::invoice::sign::InvoiceSigner::from_der(&cert_der, &key_der).unwrap();
    let key = fatoora_core::csr::SigningKey::from_der(&key_der).unwrap();
    let directory = unique_temp_path("pem-sign");
    std::fs::create_dir(&directory).unwrap();
    let cert_path = directory.join("cert.pem");
    let key_path = directory.join("key.pem");
    std::fs::write(&cert_path, signer.certificate().to_pem()).unwrap();
    std::fs::write(&key_path, key.to_pem().unwrap()).unwrap();
    let input = corpus.join("cases/simplified-invoice/input.xml");
    let run = |cert_format: &str, key_format: &str| {
        Command::new(cli_exe())
            .arg("sign")
            .arg("--invoice")
            .arg(&input)
            .arg("--cert")
            .arg(&cert_path)
            .arg("--key")
            .arg(&key_path)
            .args(["--cert-format", cert_format, "--key-format", key_format])
            .output()
            .unwrap()
    };
    let result = run("pem", "pem");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let xml = String::from_utf8(result.stdout).unwrap();
    let signed = SignedInvoice::from_xml(&xml).unwrap();
    let expected: serde_json::Value = serde_json::from_slice(
        &std::fs::read(corpus.join("cases/simplified-invoice/expected.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(
        signed.invoice_hash().as_str(),
        expected["hash"].as_str().unwrap()
    );
    assert_eq!(
        &signed.compute_invoice_hash().unwrap(),
        signed.invoice_hash()
    );
    for (cert, key) in [("pem", "der"), ("der", "pem")] {
        let result = run(cert, key);
        assert!(!result.status.success());
        assert!(result.stdout.is_empty());
        assert!(String::from_utf8_lossy(&result.stderr).contains("mixed PEM/DER formats"));
    }
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn missing_invoice_files_fail_without_success_output() {
    let missing = unique_temp_path("missing-invoice");
    for command in ["sign", "qr", "qr-read", "generate-hash", "invoice-request"] {
        let mut process = Command::new(cli_exe());
        process.arg(command).arg("--invoice").arg(&missing);
        if command == "sign" {
            process.args(["--cert", "unused", "--key", "unused"]);
        }
        let result = process.output().unwrap();
        assert!(!result.status.success(), "{command}");
        assert!(result.stdout.is_empty(), "{command}");
        let error = String::from_utf8_lossy(&result.stderr);
        assert!(error.contains("failed to read invoice file"), "{error}");
        assert!(error.contains(missing.to_str().unwrap()), "{error}");
    }
}

#[test]
fn file_output_errors_do_not_print_success_or_private_keys() {
    // Writing over a directory fails regardless of user permissions.
    let directory = unique_temp_path("unwritable-output");
    std::fs::create_dir(&directory).unwrap();
    let result = Command::new(cli_exe())
        .arg("csr")
        .arg("--csr-config")
        .arg(csr_config_fixture())
        .arg("--generated-csr")
        .arg(&directory)
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(result.stdout.is_empty());
    let error = String::from_utf8_lossy(&result.stderr);
    assert!(error.contains("failed to write CSR"));
    assert!(!error.contains("PRIVATE KEY"));
    let result = Command::new(cli_exe())
        .arg("invoice-request")
        .arg("--invoice")
        .arg(signed_invoice_fixture())
        .arg("--api-request")
        .arg(&directory)
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("failed to write request"));
    std::fs::remove_dir(directory).unwrap();
}

#[test]
fn only_the_owner_can_read_a_new_private_key() {
    let directory = unique_temp_path("private-key");
    std::fs::create_dir(&directory).unwrap();
    let write_key = |path: &Path| {
        let result = Command::new(cli_exe())
            .arg("csr")
            .arg("--csr-config")
            .arg(csr_config_fixture())
            .arg("--generated-csr")
            .arg(directory.join("csr.pem"))
            .arg("--private-key")
            .arg(path)
            .arg("--pem")
            .output()
            .unwrap();
        (result.status.success(), result.stdout, result.stderr)
    };
    let key = directory.join("key.pem");
    assert_eq!(write_key(&key), (true, vec![], vec![]));
    let first = std::fs::read_to_string(&key).unwrap();
    assert!(first.contains("PRIVATE KEY"));

    // An older, longer file that everyone can read is replaced.
    std::fs::write(&key, "x".repeat(10_000)).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = || std::fs::metadata(&key).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(), 0o600);
        std::fs::set_permissions(&key, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(write_key(&key), (true, vec![], vec![]));
        assert_eq!(mode(), 0o600);
        // A device is written to as before.
        let (success, stdout, stderr) = write_key(Path::new("/dev/stdout"));
        assert!(success && stderr.is_empty());
        assert!(String::from_utf8(stdout).unwrap().contains("PRIVATE KEY"));
    }
    #[cfg(not(unix))]
    assert_eq!(write_key(&key), (true, vec![], vec![]));
    let second = std::fs::read_to_string(&key).unwrap();
    assert!(second.starts_with("-----BEGIN") && !second.contains("xxx"));

    let (success, stdout, stderr) = write_key(&directory);
    assert!(!success && stdout.is_empty());
    let error = String::from_utf8(stderr).unwrap();
    assert!(error.contains("failed to write private key to"), "{error}");
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn qr_field_limit_counts_utf8_bytes_and_keeps_the_boundary_value() {
    let original = std::fs::read_to_string(signed_invoice_fixture()).unwrap();
    let seller = SignedInvoice::from_xml(&original)
        .unwrap()
        .data()
        .seller()
        .name()
        .to_owned();
    let unsigned = strip_qr_reference(&original);
    let path = unique_temp_path("qr-byte-boundary");
    for (name, accepted) in [
        (format!("{}a", "ش".repeat(127)), true),
        ("ش".repeat(128), false),
    ] {
        let xml = unsigned.replace(&seller, &name);
        assert_ne!(xml, unsigned);
        std::fs::write(&path, xml).unwrap();
        let output = Command::new(cli_exe())
            .args(["qr", "--invoice"])
            .arg(&path)
            .output()
            .unwrap();
        if accepted {
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
            let fields = decode_tlv(std::str::from_utf8(&output.stdout).unwrap());
            assert_eq!(fields.len(), 5);
            assert_eq!(fields[0], (1, name.as_bytes().to_vec()));
            assert_eq!(fields[0].1.len(), 255);
        } else {
            assert_eq!(output.status.code(), Some(1));
            assert!(output.stdout.is_empty());
            assert!(
                String::from_utf8_lossy(&output.stderr)
                    .contains("TLV field 1 exceeds 255 bytes (len=256)")
            );
        }
    }
    std::fs::remove_file(path).unwrap();
}

#[test]
fn validation_invalid_utf8_and_missing_files_return_execution_errors() {
    let path = unique_temp_path("invalid-utf8-validation");
    std::fs::write(&path, b"<Invoice>\xff</Invoice>").unwrap();
    for missing in [false, true] {
        if missing {
            std::fs::remove_file(&path).unwrap();
        }
        for profile in ["xsd", "zatca"] {
            let output = Command::new(cli_exe())
                .args([
                    "validate",
                    "--profile",
                    profile,
                    "--format=json",
                    "--invoice",
                ])
                .arg(&path)
                .output()
                .unwrap();
            let error = validation_json(&output, 3);
            assert_eq!(error["kind"], "io");
            assert!(error.get("report").is_none());
            assert!(
                error["message"]
                    .as_str()
                    .unwrap()
                    .contains(path.to_str().unwrap())
            );
        }
    }
}

#[test]
fn zatca_text_failure_distinguishes_execution_from_rejection() {
    let path = unique_temp_path("text-execution-failure");
    std::fs::write(&path, "<Invoice").unwrap();
    let output = Command::new(cli_exe())
        .args(["validate", "--profile=zatca", "--invoice"])
        .arg(&path)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(3));
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("Validation: execution_failed"));
    assert!(text.contains("xsd: not_run"));
    assert!(!output.stderr.is_empty());
    std::fs::remove_file(&path).unwrap();
    let missing = Command::new(cli_exe())
        .args(["validate", "--profile=zatca", "--invoice"])
        .arg(&path)
        .output()
        .unwrap();
    assert_eq!(missing.status.code(), Some(3));
    assert!(missing.stdout.is_empty());
    assert!(String::from_utf8_lossy(&missing.stderr).contains("failed to read invoice"));
}

#[test]
fn csr_stdout_contains_only_the_request_when_the_key_has_a_file() {
    use fatoora_core::{
        config::Environment,
        csr::{CsrProperties, SigningKey},
    };
    let properties = CsrProperties::from_file(csr_config_fixture()).unwrap();
    let key_path = unique_temp_path("csr-key-only");
    for pem in [false, true] {
        let mut command = Command::new(cli_exe());
        command
            .args(["csr", "--csr-config"])
            .arg(csr_config_fixture())
            .arg("--private-key")
            .arg(&key_path);
        if pem {
            command.arg("--pem");
        }
        let output = command.output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let key_text = std::fs::read_to_string(&key_path).unwrap();
        let key = if pem {
            SigningKey::from_pem(&key_text).unwrap()
        } else {
            SigningKey::from_der(&Base64::decode_vec(key_text.trim()).unwrap()).unwrap()
        };
        // Compare against the core contract to check the CLI's encoding and
        // output routing. Core tests independently verify CSR signatures.
        let expected = properties.build(&key, Environment::NonProduction).unwrap();
        let expected = if pem {
            expected.to_pem().unwrap()
        } else {
            expected.to_base64().unwrap()
        };
        assert_eq!(
            std::str::from_utf8(&output.stdout).unwrap().trim(),
            expected.trim()
        );
        assert!(!String::from_utf8_lossy(&output.stdout).contains(key_text.trim()));
    }
    std::fs::remove_file(key_path).unwrap();
}

#[test]
fn qr_rejects_aggregate_overflow_even_when_each_field_fits() {
    let original = std::fs::read_to_string(signed_invoice_fixture()).unwrap();
    let parsed = SignedInvoice::from_xml(&original).unwrap();
    let unsigned = strip_qr_reference(&original);
    let xml = unsigned
        .replace(parsed.data().seller().name(), &"A".repeat(255))
        .replace(
            parsed.data().seller().vat_id().unwrap().as_str(),
            &"3".repeat(255),
        );
    let path = unique_temp_path("qr-aggregate-limit");
    std::fs::write(&path, xml).unwrap();
    let output = Command::new(cli_exe())
        .args(["qr", "--invoice"])
        .arg(&path)
        .output()
        .unwrap();
    std::fs::remove_file(path).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("QR code payload exceeds 700 characters")
    );
}

#[test]
fn hash_of_unsigned_xml_matches_the_same_document_with_excluded_signature_fields() {
    let path = finalized_invoice_without_qr_fixture();
    let unsigned = Command::new(cli_exe())
        .args(["generate-hash", "--invoice"])
        .arg(&path)
        .output()
        .unwrap();
    let signed = Command::new(cli_exe())
        .args(["generate-hash", "--invoice"])
        .arg(signed_invoice_fixture())
        .output()
        .unwrap();
    assert!(
        unsigned.status.success(),
        "{}",
        String::from_utf8_lossy(&unsigned.stderr)
    );
    assert!(signed.status.success());
    assert_eq!(unsigned.stdout, signed.stdout);
    assert_eq!(
        Base64::decode_vec(std::str::from_utf8(&unsigned.stdout).unwrap().trim())
            .unwrap()
            .len(),
        32
    );
    std::fs::remove_file(path).unwrap();
}

#[test]
fn malformed_xml_has_command_context_and_no_success_output() {
    let path = unique_temp_path("malformed-command-input");
    std::fs::write(&path, "<Invoice>").unwrap();
    for command in ["qr", "generate-hash"] {
        let output = Command::new(cli_exe())
            .args([command, "--invoice"])
            .arg(&path)
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(
            stderr.contains(if command == "generate-hash" {
                "failed to hash invoice XML"
            } else {
                "failed to parse invoice XML"
            }),
            "{stderr}"
        );
        assert!(stderr.contains(path.to_str().unwrap()), "{stderr}");
        if command == "qr" {
            assert!(stderr.contains("signed parse error"), "{stderr}");
        }
    }
    std::fs::remove_file(path).unwrap();
}

#[test]
fn generate_hash_preserves_input_representation() {
    use fatoora_core::invoice::compute_invoice_hash;
    let unsigned = unique_temp_path("unsigned-hash-input");
    let source = std::fs::read_to_string(signed_invoice_fixture()).unwrap();
    let finalized = fatoora_core::invoice::FinalizedInvoice::from_xml(&source).unwrap();
    std::fs::write(&unsigned, finalized.to_xml().unwrap()).unwrap();
    for source in [signed_invoice_fixture(), unsigned.clone()] {
        let xml = std::fs::read_to_string(&source).unwrap();
        let changed = xml.replacen("<cbc:Percent>", "<cbc:Percent>0", 1);
        assert_ne!(xml, changed);
        let path = unique_temp_path("hash-retained-xml");
        std::fs::write(&path, &changed).unwrap();
        let output = Command::new(cli_exe())
            .args(["generate-hash", "--invoice"])
            .arg(&path)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8(output.stdout).unwrap().trim(),
            compute_invoice_hash(&changed).unwrap().as_str()
        );
        std::fs::remove_file(path).unwrap();
    }
    std::fs::remove_file(unsigned).unwrap();
}

#[test]
fn qr_command_rejects_tampered_signed_xml_without_unsigned_fallback() {
    let xml = std::fs::read_to_string(signed_invoice_fixture()).unwrap();
    let signed = SignedInvoice::from_xml(&xml).unwrap();
    let mut raw = Base64::decode_vec(signed.qr_code()).unwrap();
    raw[2] ^= 1;
    let modified = xml.replace(signed.qr_code(), &Base64::encode_string(&raw));
    let file = unique_temp_path("tampered-qr.xml");
    std::fs::write(&file, modified).unwrap();
    for command in ["qr", "qr-read", "invoice-request"] {
        let result = Command::new(cli_exe())
            .args([command, "--invoice"])
            .arg(&file)
            .output()
            .unwrap();
        assert!(!result.status.success(), "{command}");
        assert!(result.stdout.is_empty(), "{command}");
    }
    std::fs::remove_file(file).unwrap();
}

#[test]
fn qr_command_rejects_a_stamp_with_its_signature_removed() {
    let mut xml = std::fs::read_to_string(signed_invoice_fixture()).unwrap();
    let doc = roxmltree::Document::parse(&xml).unwrap();
    let range = doc
        .descendants()
        .find(|n| n.has_tag_name(("http://www.w3.org/2000/09/xmldsig#", "Signature")))
        .unwrap()
        .range();
    xml.replace_range(range, "");
    let file = unique_temp_path("missing-signature.xml");
    std::fs::write(&file, xml).unwrap();
    let result = Command::new(cli_exe())
        .args(["qr", "--invoice"])
        .arg(&file)
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(result.stdout.is_empty());
    std::fs::remove_file(file).unwrap();
}

#[test]
fn text_validation_reports_assertion_site_and_missing_xsd_input() {
    let xml = std::fs::read_to_string(standard_invoice_fixture()).unwrap();
    let changed = xml.replacen(
        "150</cbc:PriceAmount>",
        "150</cbc:PriceAmount><cbc:BaseQuantity>0</cbc:BaseQuantity>",
        1,
    );
    assert_ne!(changed, xml);
    let path = unique_temp_path("text-rule-execution-failure");
    std::fs::write(&path, changed).unwrap();
    let output = Command::new(cli_exe())
        .args(["validate", "--profile=zatca", "--invoice"])
        .arg(&path)
        .output()
        .unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(output.status.code(), Some(3));
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Validation: execution_failed"), "{stdout}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Assertion: ksa:142:BR-KSA-EN16931-11"),
        "{stderr}"
    );
    assert!(stderr.contains("Location: "), "{stderr}");

    let missing = unique_temp_path("missing-xsd-invoice");
    let output = Command::new(cli_exe())
        .args(["validate", "--invoice"])
        .arg(&missing)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("failed to read invoice file"), "{stderr}");
}

fn parity_corpus() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../fatoora-core/tests/fixtures/sdk-parity")
}

fn run_cli(args: &[&std::ffi::OsStr]) -> std::process::Output {
    Command::new(cli_exe()).args(args).output().unwrap()
}

// Stands in for an HSM: signs the 32-byte prehash as-is.
fn external_sign(prehash: &[u8], raw: bool) -> Vec<u8> {
    use k256::ecdsa::signature::hazmat::PrehashSigner;
    use k256::pkcs8::DecodePrivateKey;
    let key_der = std::fs::read(parity_corpus().join("credentials/private-key.der")).unwrap();
    let key = k256::ecdsa::SigningKey::from_pkcs8_der(&key_der).unwrap();
    let signature: k256::ecdsa::Signature = key.sign_prehash(prehash).unwrap();
    if raw {
        signature.to_bytes().to_vec()
    } else {
        signature.to_der().as_bytes().to_vec()
    }
}

#[test]
fn two_phase_invoice_signing_matches_key_signing() {
    let corpus = parity_corpus();
    let input = corpus.join("cases/simplified-invoice/input.xml");
    let cert = corpus.join("credentials/certificate.der");
    let key = corpus.join("credentials/private-key.der");
    let directory = unique_temp_path("two-phase-sign");
    std::fs::create_dir(&directory).unwrap();

    let prehash_args = |format: &str| {
        run_cli(&[
            "prehash".as_ref(),
            "--invoice".as_ref(),
            input.as_os_str(),
            "--cert".as_ref(),
            cert.as_os_str(),
            "--cert-format".as_ref(),
            "der".as_ref(),
            "--format".as_ref(),
            format.as_ref(),
        ])
    };
    let raw = prehash_args("raw");
    assert!(
        raw.status.success(),
        "{}",
        String::from_utf8_lossy(&raw.stderr)
    );
    assert_eq!(raw.stdout.len(), 32);
    let base64 = prehash_args("base64");
    assert_eq!(
        Base64::decode_vec(String::from_utf8(base64.stdout).unwrap().trim()).unwrap(),
        raw.stdout
    );
    let hex = String::from_utf8(prehash_args("hex").stdout).unwrap();
    let expected_hex: String = raw.stdout.iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(hex.trim(), expected_hex);
    let default = run_cli(&[
        "prehash".as_ref(),
        "--invoice".as_ref(),
        input.as_os_str(),
        "--cert".as_ref(),
        cert.as_os_str(),
        "--cert-format".as_ref(),
        "der".as_ref(),
    ]);
    assert_eq!(
        String::from_utf8(default.stdout).unwrap().trim(),
        Base64::encode_string(&raw.stdout),
        "base64 is the default"
    );

    let software = run_cli(&[
        "sign".as_ref(),
        "--invoice".as_ref(),
        input.as_os_str(),
        "--cert".as_ref(),
        cert.as_os_str(),
        "--key".as_ref(),
        key.as_os_str(),
        "--cert-format".as_ref(),
        "der".as_ref(),
        "--key-format".as_ref(),
        "der".as_ref(),
    ]);
    assert!(software.status.success());
    // Each run states its own signing time, so two signings of one invoice differ in it.
    // The QR code has everything else: the invoice hash, the signature, the public key and
    // the stamp of the certificate.
    let qr_code = |output: &std::process::Output| {
        let xml = String::from_utf8(output.stdout.clone()).unwrap();
        SignedInvoice::from_xml(&xml).unwrap().qr_code().to_owned()
    };

    for (format, is_raw) in [("der", false), ("raw", true)] {
        let signature = directory.join(format!("signature.{format}"));
        std::fs::write(&signature, external_sign(&raw.stdout, is_raw)).unwrap();
        let external = run_cli(&[
            "sign".as_ref(),
            "--invoice".as_ref(),
            input.as_os_str(),
            "--cert".as_ref(),
            cert.as_os_str(),
            "--cert-format".as_ref(),
            "der".as_ref(),
            "--signature".as_ref(),
            signature.as_os_str(),
            "--signature-format".as_ref(),
            format.as_ref(),
        ]);
        assert!(
            external.status.success(),
            "{}",
            String::from_utf8_lossy(&external.stderr)
        );
        assert_eq!(qr_code(&external), qr_code(&software), "{format}");
    }

    // Encoding is explicit; a DER signature declared raw is rejected.
    let signature = directory.join("signature.der");
    let mismatched = run_cli(&[
        "sign".as_ref(),
        "--invoice".as_ref(),
        input.as_os_str(),
        "--cert".as_ref(),
        cert.as_os_str(),
        "--cert-format".as_ref(),
        "der".as_ref(),
        "--signature".as_ref(),
        signature.as_os_str(),
        "--signature-format".as_ref(),
        "raw".as_ref(),
    ]);
    assert!(!mismatched.status.success());
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn sign_requires_exactly_one_of_key_or_signature() {
    let corpus = parity_corpus();
    let input = corpus.join("cases/simplified-invoice/input.xml");
    let cert = corpus.join("credentials/certificate.der");
    let neither = run_cli(&[
        "sign".as_ref(),
        "--invoice".as_ref(),
        input.as_os_str(),
        "--cert".as_ref(),
        cert.as_os_str(),
    ]);
    assert_eq!(neither.status.code(), Some(2));
    let both = run_cli(&[
        "sign".as_ref(),
        "--invoice".as_ref(),
        input.as_os_str(),
        "--cert".as_ref(),
        cert.as_os_str(),
        "--key".as_ref(),
        "key.pem".as_ref(),
        "--signature".as_ref(),
        "sig.der".as_ref(),
        "--signature-format".as_ref(),
        "der".as_ref(),
    ]);
    assert_eq!(both.status.code(), Some(2));
    let no_format = run_cli(&[
        "sign".as_ref(),
        "--invoice".as_ref(),
        input.as_os_str(),
        "--cert".as_ref(),
        cert.as_os_str(),
        "--signature".as_ref(),
        "sig.der".as_ref(),
    ]);
    assert_eq!(
        no_format.status.code(),
        Some(2),
        "--signature-format is required"
    );
}

#[test]
fn two_phase_csr_with_an_external_public_key() {
    use k256::pkcs8::{DecodePrivateKey, EncodePublicKey};
    let key_der = std::fs::read(parity_corpus().join("credentials/private-key.der")).unwrap();
    let key = k256::ecdsa::SigningKey::from_pkcs8_der(&key_der).unwrap();
    let directory = unique_temp_path("two-phase-csr");
    std::fs::create_dir(&directory).unwrap();
    let public = directory.join("public.pem");
    std::fs::write(
        &public,
        key.verifying_key()
            .to_public_key_pem(k256::pkcs8::LineEnding::LF)
            .unwrap(),
    )
    .unwrap();
    let config = csr_config_fixture();
    let prehash = run_cli(&[
        "prehash".as_ref(),
        "--csr-config".as_ref(),
        config.as_os_str(),
        "--public-key".as_ref(),
        public.as_os_str(),
        "--env".as_ref(),
        "production".as_ref(),
        "--format".as_ref(),
        "raw".as_ref(),
    ]);
    assert!(
        prehash.status.success(),
        "{}",
        String::from_utf8_lossy(&prehash.stderr)
    );
    let signature = directory.join("signature.der");
    std::fs::write(&signature, external_sign(&prehash.stdout, false)).unwrap();
    let csr = run_cli(&[
        "csr".as_ref(),
        "--csr-config".as_ref(),
        config.as_os_str(),
        "--public-key".as_ref(),
        public.as_os_str(),
        "--env".as_ref(),
        "production".as_ref(),
        "--signature".as_ref(),
        signature.as_os_str(),
        "--signature-format".as_ref(),
        "der".as_ref(),
    ]);
    assert!(
        csr.status.success(),
        "{}",
        String::from_utf8_lossy(&csr.stderr)
    );
    let der = Base64::decode_vec(String::from_utf8(csr.stdout).unwrap().trim()).unwrap();
    let csr = fatoora_core::csr::Csr::from_der(&der).unwrap();
    // Same key and properties through the library produce the same request.
    let properties: fatoora_core::csr::CsrProperties =
        std::fs::read_to_string(config).unwrap().parse().unwrap();
    let expected = properties
        .build(
            &fatoora_core::csr::SigningKey::from_der(&key_der).unwrap(),
            fatoora_core::config::Environment::Production,
        )
        .unwrap();
    assert_eq!(csr.to_der().unwrap(), expected.to_der().unwrap());
    // A private-key output makes no sense for an external key.
    let conflict = run_cli(&[
        "csr".as_ref(),
        "--csr-config".as_ref(),
        csr_config_fixture().as_os_str(),
        "--public-key".as_ref(),
        public.as_os_str(),
        "--private-key".as_ref(),
        "key.pem".as_ref(),
        "--signature".as_ref(),
        signature.as_os_str(),
        "--signature-format".as_ref(),
        "der".as_ref(),
    ]);
    assert_eq!(conflict.status.code(), Some(2));
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn cert_info_reports_zatca_fields() {
    let cert = parity_corpus().join("credentials/certificate.der");
    let output = run_cli(&[
        "cert-info".as_ref(),
        "--cert".as_ref(),
        cert.as_os_str(),
        "--cert-format".as_ref(),
        "der".as_ref(),
        "--format".as_ref(),
        "json".as_ref(),
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let info: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(info["vat_number"], "399999999900003");
    assert_eq!(info["invoice_types"], "1100");
    assert_eq!(info["permits_standard_invoices"], true);
    assert_eq!(info["permits_simplified_invoices"], true);
    assert_eq!(info["not_after"], "2029-01-09T09:19:30+00:00");
    assert!(
        info["issuer"]
            .as_str()
            .unwrap()
            .contains("PRZEINVOICESCA4-CA")
    );
}

#[test]
fn external_csr_covers_formats_environments_and_outputs() {
    use k256::pkcs8::{DecodePrivateKey, EncodePublicKey};
    let key_der = std::fs::read(parity_corpus().join("credentials/private-key.der")).unwrap();
    let key = k256::ecdsa::SigningKey::from_pkcs8_der(&key_der).unwrap();
    let directory = unique_temp_path("external-csr-formats");
    std::fs::create_dir(&directory).unwrap();
    let public = directory.join("public.der");
    std::fs::write(
        &public,
        key.verifying_key().to_public_key_der().unwrap().as_bytes(),
    )
    .unwrap();
    let config = csr_config_fixture();
    let prehash = run_cli(&[
        "prehash".as_ref(),
        "--csr-config".as_ref(),
        config.as_os_str(),
        "--public-key".as_ref(),
        public.as_os_str(),
        "--public-key-format".as_ref(),
        "der".as_ref(),
        "--env".as_ref(),
        "simulation".as_ref(),
        "--format".as_ref(),
        "raw".as_ref(),
    ]);
    assert!(
        prehash.status.success(),
        "{}",
        String::from_utf8_lossy(&prehash.stderr)
    );
    let signature = directory.join("signature.raw");
    std::fs::write(&signature, external_sign(&prehash.stdout, true)).unwrap();
    let output = directory.join("csr.pem");
    let csr = run_cli(&[
        "csr".as_ref(),
        "--csr-config".as_ref(),
        config.as_os_str(),
        "--public-key".as_ref(),
        public.as_os_str(),
        "--public-key-format".as_ref(),
        "der".as_ref(),
        "--env".as_ref(),
        "simulation".as_ref(),
        "--signature".as_ref(),
        signature.as_os_str(),
        "--signature-format".as_ref(),
        "raw".as_ref(),
        "--pem".as_ref(),
        "--generated-csr".as_ref(),
        output.as_os_str(),
    ]);
    assert!(
        csr.status.success(),
        "{}",
        String::from_utf8_lossy(&csr.stderr)
    );
    let pem = std::fs::read_to_string(&output).unwrap();
    assert!(pem.starts_with("-----BEGIN CERTIFICATE REQUEST-----"));

    // A signature over the simulation request does not complete a production one.
    let mismatch = run_cli(&[
        "csr".as_ref(),
        "--csr-config".as_ref(),
        config.as_os_str(),
        "--public-key".as_ref(),
        public.as_os_str(),
        "--public-key-format".as_ref(),
        "der".as_ref(),
        "--env".as_ref(),
        "production".as_ref(),
        "--signature".as_ref(),
        signature.as_os_str(),
        "--signature-format".as_ref(),
        "raw".as_ref(),
    ]);
    assert!(!mismatch.status.success());

    // --signature without --public-key would sign with a fresh key: rejected.
    let without_key = run_cli(&[
        "csr".as_ref(),
        "--csr-config".as_ref(),
        config.as_os_str(),
        "--signature".as_ref(),
        signature.as_os_str(),
        "--signature-format".as_ref(),
        "raw".as_ref(),
    ]);
    assert!(!without_key.status.success());
    assert!(String::from_utf8_lossy(&without_key.stderr).contains("--public-key"));

    // Software CSRs honor --env too.
    let software = run_cli(&[
        "csr".as_ref(),
        "--csr-config".as_ref(),
        config.as_os_str(),
        "--env".as_ref(),
        "production".as_ref(),
    ]);
    assert!(software.status.success());
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn prehash_requires_a_complete_input_pair_and_external_sign_writes_files() {
    let corpus = parity_corpus();
    let cert = corpus.join("credentials/certificate.der");
    let incomplete = run_cli(&["prehash".as_ref(), "--cert".as_ref(), cert.as_os_str()]);
    assert!(!incomplete.status.success());
    assert!(String::from_utf8_lossy(&incomplete.stderr).contains("prehash needs"));

    let directory = unique_temp_path("external-sign-files");
    std::fs::create_dir(&directory).unwrap();
    let cert_pem = directory.join("cert.pem");
    let cert_der = std::fs::read(&cert).unwrap();
    std::fs::write(
        &cert_pem,
        fatoora_core::certificate::Certificate::from_der(&cert_der)
            .unwrap()
            .to_pem(),
    )
    .unwrap();
    let input = corpus.join("cases/simplified-invoice/input.xml");
    let prehash = run_cli(&[
        "prehash".as_ref(),
        "--invoice".as_ref(),
        input.as_os_str(),
        "--cert".as_ref(),
        cert_pem.as_os_str(),
        "--format".as_ref(),
        "raw".as_ref(),
    ]);
    assert!(prehash.status.success());
    let signature = directory.join("signature.der");
    std::fs::write(&signature, external_sign(&prehash.stdout, false)).unwrap();
    let signed = directory.join("signed.xml");
    let result = run_cli(&[
        "sign".as_ref(),
        "--invoice".as_ref(),
        input.as_os_str(),
        "--cert".as_ref(),
        cert_pem.as_os_str(),
        "--signature".as_ref(),
        signature.as_os_str(),
        "--signature-format".as_ref(),
        "der".as_ref(),
        "--signed-invoice".as_ref(),
        signed.as_os_str(),
    ]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(
        std::fs::read_to_string(&signed)
            .unwrap()
            .contains("ds:SignatureValue")
    );

    let missing = run_cli(&[
        "sign".as_ref(),
        "--invoice".as_ref(),
        input.as_os_str(),
        "--cert".as_ref(),
        cert_pem.as_os_str(),
        "--signature".as_ref(),
        directory.join("absent.der").as_os_str(),
        "--signature-format".as_ref(),
        "der".as_ref(),
    ]);
    assert!(String::from_utf8_lossy(&missing.stderr).contains("failed to read signature file"));
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn cert_info_text_output_and_errors() {
    let pem =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../docs/assets/examples/certificate.pem");
    let output = run_cli(&["cert-info".as_ref(), "--cert".as_ref(), pem.as_os_str()]);
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    for expected in [
        "Subject:",
        "Issuer:",
        "Serial number:",
        "Not after:     2029-01-09T09:19:30+00:00",
        "VAT number:    399999999900003",
        "Invoice types: 1100 (standard: true, simplified: true)",
    ] {
        assert!(text.contains(expected), "{expected}\n{text}");
    }
    let invalid = run_cli(&[
        "cert-info".as_ref(),
        "--cert".as_ref(),
        csr_config_fixture().as_os_str(),
    ]);
    assert!(!invalid.status.success());
    assert!(String::from_utf8_lossy(&invalid.stderr).contains("failed to parse certificate"));
}

/// The public sample certificate of the ZATCA SDK, encoded like a `binarySecurityToken`.
const TOKEN: &str = include_str!("../../fatoora-core/tests/fixtures/certs/zatca_cert_b64.txt");
const SECRET: &str = "made-up-secret";

fn cert_info(arguments: &[&str]) -> std::process::Output {
    let mut all = vec!["cert-info".as_ref()];
    all.extend(arguments.iter().map(std::ffi::OsStr::new));
    run_cli(&all)
}

/// Neither stream has the secret or the token.
fn assert_no_credentials(output: &std::process::Output) {
    for stream in [&output.stdout, &output.stderr] {
        let text = String::from_utf8_lossy(stream);
        assert!(!text.contains(SECRET), "{text}");
        assert!(!text.contains(&TOKEN.trim()[..40]), "{text}");
    }
}

#[test]
fn cert_info_reads_the_certificate_from_a_credentials_answer() {
    use fatoora_core::certificate::Certificate;
    let directory = unique_temp_path("cert-info-credentials");
    std::fs::create_dir(&directory).unwrap();
    let path = directory.join("credentials.json");
    let file = path.to_str().unwrap();
    let certificate = Certificate::from_binary_security_token(TOKEN.trim()).unwrap();
    let fields = serde_json::json!({
        "requestID": 1234567890123u64, "dispositionMessage": "ISSUED",
        "binarySecurityToken": TOKEN.trim(), "secret": SECRET,
    });
    // A renewal can have the fields in `value`.
    for answer in [
        fields.clone(),
        serde_json::json!({ "value": fields.clone() }),
    ] {
        std::fs::write(&path, answer.to_string()).unwrap();
        let pem = cert_info(&["--credentials", file, "--format", "pem"]);
        assert!(pem.status.success());
        assert_eq!(
            String::from_utf8_lossy(&pem.stdout).replace("\r\n", "\n"),
            certificate.to_pem()
        );
        assert_no_credentials(&pem);
        for format in ["text", "json"] {
            let info = cert_info(&["--credentials", file, "--format", format]);
            assert!(info.status.success());
            assert!(String::from_utf8_lossy(&info.stdout).contains("399999999900003"));
            assert_no_credentials(&info);
        }
    }

    // The temporary credentials of a renewal: the certificate is right, but not for real invoices.
    let mut provisional = fields.clone();
    provisional["dispositionMessage"] = "NOT_COMPLIANT".into();
    // The message and the token in different objects.
    let mut message_outside = serde_json::json!({ "value": fields.clone() });
    message_outside["dispositionMessage"] = "NOT_COMPLIANT".into();
    let mut message_inside = fields.clone();
    message_inside["value"] = serde_json::json!({ "dispositionMessage": "NOT_COMPLIANT" });
    for (answer, warns) in [
        (serde_json::json!({ "value": provisional }), true),
        (provisional, true),
        (message_outside, true),
        (message_inside, true),
        (fields, false),
    ] {
        std::fs::write(&path, answer.to_string()).unwrap();
        let pem = cert_info(&["--credentials", file, "--format", "pem"]);
        assert_eq!(
            String::from_utf8_lossy(&pem.stdout).replace("\r\n", "\n"),
            certificate.to_pem()
        );
        assert_no_credentials(&pem);
        let warning = String::from_utf8_lossy(&pem.stderr);
        assert_eq!(warning.contains("NOT_COMPLIANT"), warns, "{warning}");
    }

    // The saved certificate signs, and other certificates can be converted too.
    let der = directory.join("certificate.der");
    std::fs::write(&der, certificate.to_der()).unwrap();
    let der = der.to_str().unwrap();
    let pem = cert_info(&["--cert", der, "--cert-format", "der", "--format", "pem"]);
    assert_eq!(
        Certificate::from_pem(&String::from_utf8(pem.stdout).unwrap()).unwrap(),
        certificate
    );
}

#[test]
fn cert_info_errors_never_repeat_the_credentials() {
    let directory = unique_temp_path("cert-info-errors");
    std::fs::create_dir(&directory).unwrap();
    let path = directory.join("credentials.json");
    let file = path.to_str().unwrap();
    let token = TOKEN.trim();
    let fail = |arguments: &[&str]| {
        let output = cert_info(arguments);
        assert!(!output.status.success(), "{arguments:?}");
        assert!(output.stdout.is_empty());
        assert_no_credentials(&output);
        String::from_utf8(output.stderr).unwrap()
    };
    for (content, message) in [
        (
            format!(r#"{{"binarySecurityToken":"{token}","secret":"{SECRET}""#),
            "is not valid JSON",
        ),
        (format!("{token}:{SECRET}"), "is not valid JSON"),
        (
            serde_json::json!({"secret": SECRET, "token": token}).to_string(),
            "has no `binarySecurityToken`",
        ),
        (
            serde_json::json!({"binarySecurityToken": [token], "secret": SECRET}).to_string(),
            "has no `binarySecurityToken`",
        ),
        (
            serde_json::json!({
                "binarySecurityToken": token, "secret": SECRET,
                "value": {"binarySecurityToken": "b3RoZXI="},
            })
            .to_string(),
            "has two `binarySecurityToken` fields",
        ),
        (
            serde_json::json!([token, SECRET]).to_string(),
            "has no `binarySecurityToken`",
        ),
        (
            serde_json::json!({"binarySecurityToken": format!("{token}!"), "secret": SECRET})
                .to_string(),
            "the token is not Base64",
        ),
    ] {
        std::fs::write(&path, content).unwrap();
        let error = fail(&["--credentials", file, "--format", "pem"]);
        assert!(error.contains(message), "{error}");
    }
    // The credentials themselves, in place of the file.
    let pasted = serde_json::json!({"binarySecurityToken": token, "secret": SECRET}).to_string();
    let error = fail(&["--credentials", &pasted]);
    assert!(
        error.contains("failed to read the --credentials file"),
        "{error}"
    );

    // The token or the secret in a wrong place.
    for pasted in [token, SECRET] {
        let error = fail(&["--cert", pasted]);
        assert!(error.contains("failed to read cert file"), "{error}");
        let error = fail(&["--cert", pasted, "--cert-format", "der"]);
        assert!(error.contains("failed to read cert file"), "{error}");
        let error = fail(&[pasted]);
        assert!(error.contains("unexpected argument '<value>'"), "{error}");
        let error = fail(&["--credentials", file, "--format", pasted]);
        assert!(error.contains("invalid value '<value>'"), "{error}");
    }
    let error = fail(&["--wrong"]);
    assert!(error.contains("unexpected argument '--wrong'"), "{error}");

    let error = fail(&[]);
    assert!(
        error.contains("--cert") && error.contains("--credentials"),
        "{error}"
    );
    let error = fail(&["--credentials", file, "--cert", file]);
    assert!(error.contains("cannot be used with"), "{error}");
    let error = fail(&["--credentials", file, "--cert-format", "der"]);
    assert!(error.contains("cannot be used with"), "{error}");
}

#[test]
fn external_signing_inputs_report_missing_files() {
    let corpus = parity_corpus();
    let cert = corpus.join("credentials/certificate.der");
    let input = corpus.join("cases/simplified-invoice/input.xml");
    let absent = unique_temp_path("absent-input");
    let stderr = |args: &[&std::ffi::OsStr]| {
        let output = run_cli(args);
        assert!(!output.status.success());
        String::from_utf8_lossy(&output.stderr).into_owned()
    };
    assert!(
        stderr(&[
            "prehash".as_ref(),
            "--invoice".as_ref(),
            absent.as_os_str(),
            "--cert".as_ref(),
            cert.as_os_str(),
            "--cert-format".as_ref(),
            "der".as_ref(),
        ])
        .contains("failed to read invoice file")
    );
    assert!(
        stderr(&[
            "prehash".as_ref(),
            "--invoice".as_ref(),
            input.as_os_str(),
            "--cert".as_ref(),
            absent.as_os_str(),
        ])
        .contains("failed to read cert file")
    );
    for format in ["pem", "der"] {
        assert!(
            stderr(&[
                "prehash".as_ref(),
                "--csr-config".as_ref(),
                csr_config_fixture().as_os_str(),
                "--public-key".as_ref(),
                absent.as_os_str(),
                "--public-key-format".as_ref(),
                format.as_ref(),
            ])
            .contains("failed to read public key file"),
            "{format}"
        );
    }
    assert!(
        stderr(&[
            "prehash".as_ref(),
            "--csr-config".as_ref(),
            absent.as_os_str(),
            "--public-key".as_ref(),
            absent.as_os_str(),
        ])
        .contains("failed to read public key file")
    );
    let public = unique_temp_path("public-key.pem");
    std::fs::write(
        &public,
        "-----BEGIN PUBLIC KEY-----\nAAAA\n-----END PUBLIC KEY-----\n",
    )
    .unwrap();
    assert!(
        stderr(&[
            "prehash".as_ref(),
            "--csr-config".as_ref(),
            absent.as_os_str(),
            "--public-key".as_ref(),
            public.as_os_str(),
        ])
        .contains("failed to parse public key")
    );
    std::fs::remove_file(public).unwrap();
}

#[test]
fn external_outputs_report_unwritable_paths_and_csr_config_errors() {
    use k256::pkcs8::{DecodePrivateKey, EncodePublicKey};
    let corpus = parity_corpus();
    let key_der = std::fs::read(corpus.join("credentials/private-key.der")).unwrap();
    let key = k256::ecdsa::SigningKey::from_pkcs8_der(&key_der).unwrap();
    let directory = unique_temp_path("unwritable-output");
    std::fs::create_dir(&directory).unwrap();
    let public = directory.join("public.pem");
    std::fs::write(
        &public,
        key.verifying_key()
            .to_public_key_pem(k256::pkcs8::LineEnding::LF)
            .unwrap(),
    )
    .unwrap();
    let missing_config = run_cli(&[
        "prehash".as_ref(),
        "--csr-config".as_ref(),
        directory.join("absent.properties").as_os_str(),
        "--public-key".as_ref(),
        public.as_os_str(),
    ]);
    assert!(String::from_utf8_lossy(&missing_config.stderr).contains("failed to read CSR config"));

    let input = corpus.join("cases/simplified-invoice/input.xml");
    let cert = corpus.join("credentials/certificate.der");
    let prehash = run_cli(&[
        "prehash".as_ref(),
        "--invoice".as_ref(),
        input.as_os_str(),
        "--cert".as_ref(),
        cert.as_os_str(),
        "--cert-format".as_ref(),
        "der".as_ref(),
        "--format".as_ref(),
        "raw".as_ref(),
    ]);
    let signature = directory.join("signature.der");
    std::fs::write(&signature, external_sign(&prehash.stdout, false)).unwrap();
    let unwritable = directory.join("no-such-dir").join("signed.xml");
    let output = run_cli(&[
        "sign".as_ref(),
        "--invoice".as_ref(),
        input.as_os_str(),
        "--cert".as_ref(),
        cert.as_os_str(),
        "--cert-format".as_ref(),
        "der".as_ref(),
        "--signature".as_ref(),
        signature.as_os_str(),
        "--signature-format".as_ref(),
        "der".as_ref(),
        "--signed-invoice".as_ref(),
        unwritable.as_os_str(),
    ]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("failed to write signed invoice"));
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn cert_info_reports_absent_zatca_fields() {
    use std::str::FromStr;
    use x509_cert::builder::{Builder, CertificateBuilder, profile};
    use x509_cert::der::EncodePem;
    let key = k256::ecdsa::SigningKey::from_bytes((&[0x51; 32]).into()).unwrap();
    let subject = x509_cert::name::Name::from_str("CN=Plain,O=Test,C=SA").unwrap();
    let spki = x509_cert::spki::SubjectPublicKeyInfo::from_key(key.verifying_key()).unwrap();
    let certificate = CertificateBuilder::new(
        profile::cabf::Root::new(false, subject).unwrap(),
        x509_cert::serial_number::SerialNumber::from(1u32),
        x509_cert::time::Validity::from_now(std::time::Duration::from_secs(3600)).unwrap(),
        spki,
    )
    .unwrap()
    .build::<_, k256::ecdsa::DerSignature>(&key)
    .unwrap();
    let path = unique_temp_path("plain-cert.pem");
    std::fs::write(
        &path,
        certificate
            .to_pem(x509_cert::der::pem::LineEnding::LF)
            .unwrap(),
    )
    .unwrap();
    let text = run_cli(&["cert-info".as_ref(), "--cert".as_ref(), path.as_os_str()]);
    let text = String::from_utf8(text.stdout).unwrap();
    assert!(text.contains("VAT number:    (absent)"), "{text}");
    assert!(
        text.contains("Invoice types: (absent) (standard: false, simplified: false)"),
        "{text}"
    );
    let json = run_cli(&[
        "cert-info".as_ref(),
        "--cert".as_ref(),
        path.as_os_str(),
        "--format".as_ref(),
        "json".as_ref(),
    ]);
    let info: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
    assert!(info["vat_number"].is_null() && info["invoice_types"].is_null());
    assert_eq!(info["permits_standard_invoices"], false);
    std::fs::remove_file(path).unwrap();
}
