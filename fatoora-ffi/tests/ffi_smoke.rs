use diplomat_runtime::DiplomatWrite;
use fatoora_ffi::common::ffi::BindingError;
use fatoora_ffi::common::ffi::Environment;
use fatoora_ffi::crypto::ffi::{
    Certificate as FfiCertificate, Csr, CsrProperties, InvoiceSigner, PublicKey, SigningKey,
};
use fatoora_ffi::invoice::ffi::{FinalizedInvoice, SignedInvoice, Xml};

const INVOICE: &[u8] =
    include_bytes!("../../fatoora-core/tests/fixtures/invoices/sample-simplified-invoice.xml");
const CERT: &[u8] =
    include_bytes!("../../fatoora-core/tests/fixtures/sdk-parity/credentials/certificate.der");
const KEY: &[u8] =
    include_bytes!("../../fatoora-core/tests/fixtures/sdk-parity/credentials/private-key.der");

fn ok<T>(result: Result<T, Box<BindingError>>) -> T {
    result.unwrap_or_else(|e| {
        panic!(
            "binding error {}: {}",
            e.code(),
            written(|out| e.message(out))
        )
    })
}

#[test]
fn signing_consumes_finalized_and_preserves_signed_xml_exactly() {
    let signer = ok(InvoiceSigner::from_der(CERT, KEY));
    let mut invoice = ok(FinalizedInvoice::from_xml(INVOICE));
    let data_before = ok(invoice.data());
    let unsigned_hash = written(|out| ok(invoice.hash(out)));
    let mut signed = ok(signer.sign(&mut invoice));
    assert!(invoice.data().is_err());
    assert!(invoice.totals().is_err());
    assert!(signer.sign(&mut invoice).is_err());
    assert_eq!(written(|out| ok(data_before.id(out))), "SME00010");
    let xml = written(|out| ok(signed.xml(out)));
    assert_eq!(written(|out| ok(signed.hash(out))), unsigned_hash);
    assert!(!written(|out| ok(signed.signature(out))).is_empty());
    assert!(!written(|out| ok(signed.qr_code(out))).is_empty());
    let parsed = ok(SignedInvoice::from_xml(xml.as_bytes()));
    assert_eq!(written(|out| ok(parsed.xml(out))), xml);
    assert_eq!(written(|out| ok(signed.into_xml(out))), xml);
    assert!(signed.data().is_err());
    written(|out| assert!(signed.xml(out).is_err()));
    written(|out| assert!(signed.into_xml(out).is_err()));
    // The nullable-string pair reports consumption instead of absence.
    assert!(signed.zatca_key_signature_present().is_err());
    written(|out| assert!(signed.zatca_key_signature(out).is_err()));
}

#[test]
fn failed_signing_also_consumes_finalized_invoice() {
    // X.509 BIT STRING permits unused bits; invoice signing requires a byte-aligned
    // certificate signature. Change just that field to exercise a real signing error.
    fn tlv(bytes: &[u8], offset: usize) -> (usize, usize) {
        let first = bytes[offset + 1];
        if first < 128 {
            (offset + 2, usize::from(first))
        } else {
            let count = usize::from(first & 127);
            let length = bytes[offset + 2..offset + 2 + count]
                .iter()
                .fold(0usize, |n, byte| (n << 8) | usize::from(*byte));
            (offset + 2 + count, length)
        }
    }
    let mut cert = CERT.to_vec();
    let (sequence, _) = tlv(&cert, 0);
    let (tbs, tbs_len) = tlv(&cert, sequence);
    let (algorithm, algorithm_len) = tlv(&cert, tbs + tbs_len);
    let signature_tag = algorithm + algorithm_len;
    assert_eq!(cert[signature_tag], 3);
    let (signature, signature_len) = tlv(&cert, signature_tag);
    assert_eq!(cert[signature], 0);
    cert[signature] = 1;
    cert[signature + signature_len - 1] &= 0xfe;
    let signer = ok(InvoiceSigner::from_der(&cert, KEY));
    let mut invoice = ok(FinalizedInvoice::from_xml(INVOICE));
    let error = signer
        .sign(&mut invoice)
        .err()
        .expect("unaligned signature must fail");
    assert!(written(|out| error.message(out)).contains("not byte-aligned"));
    assert!(invoice.data().is_err());
    written(|out| assert!(invoice.xml(out).is_err()));
    assert_eq!(signer.sign(&mut invoice).err().unwrap().code(), 1);
}

#[test]
fn imported_signed_xml_retains_whitespace_and_declaration() {
    // The fixed fixture is an independent document, not serialized by these bindings.
    let source = std::str::from_utf8(INVOICE).unwrap();
    let mut invoice = ok(SignedInvoice::from_xml(INVOICE));
    assert_eq!(
        written(|out| ok(invoice.hash(out))),
        written(|out| ok(Xml::hash(INVOICE, out)))
    );
    assert_eq!(written(|out| ok(invoice.xml(out))), source);
    assert_eq!(written(|out| ok(invoice.into_xml(out))), source);
}

#[test]
fn file_parsing_and_validation_errors_remain_structured() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../fatoora-core/tests/fixtures/invoices/sample-simplified-invoice.xml");
    let invoice = ok(FinalizedInvoice::from_file(
        path.to_str().unwrap().as_bytes(),
    ));
    assert_eq!(written(|out| ok(ok(invoice.data()).id(out))), "SME00010");
    assert!(FinalizedInvoice::from_file(b"/no/such/invoice.xml").is_err());
    assert!(FinalizedInvoice::from_file(b"bad\0path").is_err());
    assert!(SignedInvoice::from_xml(b"<nope/>").is_err());
    assert!(FinalizedInvoice::from_xml(&[0xff]).is_err());
    assert!(FinalizedInvoice::from_xml(b"<Invoice/>\0").is_err());
    let error = Xml::validate(b"<Invoice/>").err().unwrap();
    let details: serde_json::Value =
        serde_json::from_str(&written(|out| error.details_json(out))).unwrap();
    assert!(details["type"].is_string());
    assert!(Xml::validate(&[0xff]).is_err());
    written(|out| assert!(Xml::hash(b"<bad\0", out).is_err()));
}

#[test]
fn csr_build_preserves_subject_key_and_owned_extensions() {
    let props = ok(CsrProperties::from_str(include_bytes!(
        "../../fatoora-core/tests/fixtures/csr-configs/csr-config-example-EN.properties"
    )));
    let key = ok(SigningKey::from_der(KEY));
    let csr = ok(props.build(&key, Environment::NonProduction));
    let der = ok(csr.to_der());
    let parsed = ok(Csr::from_der(der.as_slice()));
    let pem = written(|out| ok(parsed.to_pem(out)));
    let parsed = ok(Csr::from_pem(pem.as_bytes()));
    assert!(Csr::from_pem(b"\xff").is_err() && Csr::from_pem(b"no PEM").is_err());
    assert_eq!(ok(parsed.to_der()).as_slice(), der.as_slice());
    // The saved request is signed, and asks for the public key of this signing key.
    assert!(parsed.verify().is_ok());
    let spki =
        |key: Box<fatoora_ffi::crypto::ffi::PublicKey>| key.to_spki_der().as_slice().to_vec();
    assert_eq!(spki(ok(parsed.public_key())), spki(ok(key.public_key())));
    let other = ok(SigningKey::generate());
    assert_ne!(spki(ok(parsed.public_key())), spki(ok(other.public_key())));
    let mut changed = der.as_slice().to_vec();
    let at = changed.windows(7).position(|w| w == b"Maximum").unwrap();
    changed[at + 1] = b'i';
    let changed = ok(Csr::from_der(&changed));
    assert_eq!(changed.verify().err().map(|error| error.code()), Some(1));
    let subject = written(|out| ok(parsed.subject_string(out)));
    assert!(subject.contains("C=SA"));
    let extensions = ok(parsed.extension_values_der());
    assert!(!extensions.is_empty());
    let first = ok(extensions.get(0));
    assert!(extensions.get(extensions.len()).is_err());
    drop(extensions);
    drop(parsed);
    drop(csr);
    assert!(!first.as_slice().is_empty());
}

#[test]
fn signer_certificate_der_is_exact_and_xml_errors_are_fallible() {
    let signer = ok(InvoiceSigner::from_der(CERT, KEY));
    assert_eq!(signer.certificate().to_der().as_slice(), CERT);
    written(|out| assert!(signer.sign_xml(b"<broken", out).is_err()));
    written(|out| assert!(signer.sign_xml(b"<Invoice/>\0", out).is_err()));
}

fn written(f: impl FnOnce(&mut DiplomatWrite)) -> String {
    struct Writer(*mut DiplomatWrite);
    impl Drop for Writer {
        fn drop(&mut self) {
            unsafe {
                diplomat_runtime::diplomat_buffer_write_destroy(self.0);
            }
        }
    }
    let out = Writer(diplomat_runtime::diplomat_buffer_write_create(0));
    unsafe {
        f(&mut *out.0);
        std::str::from_utf8((*out.0).as_bytes()).unwrap().to_owned()
    }
}

#[test]
fn pem_signing_and_exports_preserve_certificate_key_and_signature() {
    use base64ct::{Base64, Encoding};
    use k256::{
        ecdsa::{Signature, VerifyingKey, signature::Verifier},
        pkcs8::DecodePublicKey,
    };
    use x509_cert::{
        Certificate,
        der::{Decode, Encode, EncodePem, pem::LineEnding},
    };
    let certificate = Certificate::from_der(CERT).unwrap();
    let cert_pem = certificate.to_pem(LineEnding::LF).unwrap();
    let key = ok(SigningKey::from_der(KEY));
    let key_pem = written(|out| ok(key.to_pem(out)));
    let restored_key = ok(SigningKey::from_pem(key_pem.as_bytes()));
    assert_eq!(ok(restored_key.to_der()).as_slice(), KEY);
    let signer = ok(InvoiceSigner::from_pem(
        cert_pem.as_bytes(),
        key_pem.as_bytes(),
    ));
    drop(restored_key);
    drop(key);
    assert_eq!(
        written(|out| ok(signer.certificate().to_pem(out))),
        cert_pem
    );
    let xml = written(|out| ok(signer.sign_xml(INVOICE, out)));
    let signed = ok(SignedInvoice::from_xml(xml.as_bytes()));
    let public_key = Base64::decode_vec(&written(|out| ok(signed.public_key(out)))).unwrap();
    assert_eq!(
        public_key,
        certificate
            .tbs_certificate()
            .subject_public_key_info()
            .to_der()
            .unwrap()
    );
    let verifying = VerifyingKey::from_public_key_der(&public_key).unwrap();
    let signature = Signature::from_der(
        &Base64::decode_vec(&written(|out| ok(signed.signature(out)))).unwrap(),
    )
    .unwrap();
    let hash = Base64::decode_vec(&written(|out| ok(signed.invoice_hash(out)))).unwrap();
    verifying.verify(&hash, &signature).unwrap();
    let mut tampered = hash;
    tampered[0] ^= 1;
    assert!(verifying.verify(&tampered, &signature).is_err());
    assert_eq!(
        Base64::decode_vec(&written(|out| ok(signed.to_xml_base64(out)))).unwrap(),
        xml.as_bytes()
    );
    assert_eq!(
        written(|out| ok(signed.issuer(out))),
        "CN=PRZEINVOICESCA4-CA, DC=extgazt, DC=gov, DC=local"
    );
    assert_eq!(
        written(|out| ok(signed.signing_time(out))),
        "2025-07-22T15:51:28"
    );
    assert!(ok(signed.zatca_key_signature_present()));
    assert_eq!(
        Base64::decode_vec(&written(|out| ok(signed.zatca_key_signature(out)))).unwrap(),
        certificate.signature().as_bytes().unwrap()
    );
}

#[test]
fn csr_binding_encodings_preserve_proof_of_possession_and_environment() {
    use base64ct::{Base64, Encoding};
    use k256::ecdsa::{Signature, VerifyingKey, signature::Verifier};
    use x509_cert::{
        der::{Decode, DecodePem, Encode},
        request::CertReq,
    };
    let props = ok(CsrProperties::new(
        b"Device",
        b"1-TST|2-TST|3-123",
        b"399999999900003",
        b"Branch",
        b"Company",
        b"SA",
        b"1100",
        b"Riyadh",
        b"Supply",
    ));
    let key = ok(SigningKey::from_der(KEY));
    for (env, template) in [
        (Environment::NonProduction, "TSTZATCA-Code-Signing"),
        (Environment::Simulation, "PREZATCA-Code-Signing"),
        (Environment::Production, "ZATCA-Code-Signing"),
    ] {
        let csr = ok(props.build(&key, env));
        let der = ok(csr.to_der());
        let pem = written(|out| ok(csr.to_pem(out)));
        assert_eq!(
            CertReq::from_pem(&pem).unwrap().to_der().unwrap(),
            der.as_slice()
        );
        assert_eq!(
            Base64::decode_vec(&written(|out| ok(csr.to_base64(out)))).unwrap(),
            der.as_slice()
        );
        assert_eq!(
            Base64::decode_vec(&written(|out| ok(csr.to_pem_base64(out)))).unwrap(),
            pem.as_bytes()
        );
        let parsed = CertReq::from_der(der.as_slice()).unwrap();
        assert_eq!(
            std::str::from_utf8(
                parsed
                    .info
                    .subject
                    .iter()
                    .find(|attr| attr.oid.to_string() == "2.5.4.3")
                    .unwrap()
                    .value
                    .value()
            )
            .unwrap(),
            "Device"
        );
        let verifying = VerifyingKey::from_sec1_bytes(
            parsed
                .info
                .public_key
                .subject_public_key
                .as_bytes()
                .unwrap(),
        )
        .unwrap();
        let signature = Signature::from_der(parsed.signature.as_bytes().unwrap()).unwrap();
        verifying
            .verify(&parsed.info.to_der().unwrap(), &signature)
            .unwrap();
        let extensions = ok(csr.extension_values_der());
        let mut templates = Vec::new();
        for i in 0..extensions.len() {
            let bytes = ok(extensions.get(i));
            for ext in x509_cert::ext::Extensions::from_der(bytes.as_slice()).unwrap() {
                if ext.extn_id.to_string() == "1.3.6.1.4.1.311.20.2" {
                    templates.push(
                        x509_cert::der::asn1::Utf8StringRef::from_der(ext.extn_value.as_bytes())
                            .unwrap()
                            .as_str()
                            .to_owned(),
                    );
                }
            }
        }
        assert_eq!(templates, [template]);
    }
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../fatoora-core/tests/fixtures/csr-configs/csr-config-example-EN.properties");
    let from_file = ok(CsrProperties::from_file(path.to_str().unwrap().as_bytes()));
    let csr = ok(from_file.build(&key, Environment::NonProduction));
    let parsed = CertReq::from_der(ok(csr.to_der()).as_slice()).unwrap();
    assert_eq!(
        std::str::from_utf8(
            parsed
                .info
                .subject
                .iter()
                .find(|attr| attr.oid.to_string() == "2.5.4.3")
                .unwrap()
                .value
                .value()
        )
        .unwrap(),
        "TST-886431145-399999999900003"
    );
}

#[test]
fn signed_file_metadata_and_totals_remain_owned_after_consumption() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../fatoora-core/tests/fixtures/invoices/sample-simplified-invoice.xml");
    let mut signed = ok(SignedInvoice::from_file(path.to_str().unwrap().as_bytes()));
    let totals = ok(signed.totals());
    assert_eq!(
        written(|out| ok(signed.serial(out))),
        "379112742831380471835263969587287663520528387"
    );
    assert_eq!(
        written(|out| ok(signed.cert_hash(out))),
        "ZDMwMmI0MTE1NzVjOTU2NTk4YzVlODhhYmI0ODU2NDUyNTU2YTVhYjhhMDFmN2FjYjk1YTA2OWQ0NjY2MjQ4NQ=="
    );
    assert_eq!(
        written(|out| ok(signed.signed_props_hash(out))),
        "ZmMwY2ZhNDljNzNjZDA5NmY4NDM4MmY1ZmY1YTA0NjY3MzY4NzMxOGJhYmZmNWU1OGYzZWJlODI3ZDgyZGVkZA=="
    );
    assert_eq!(written(|out| ok(ok(signed.data()).id(out))), "SME00010");
    written(|out| ok(signed.into_xml(out)));
    assert!(signed.totals().is_err());
    drop(signed);
    assert_eq!(written(|out| ok(totals.prepaid_amount(out))), "0");
    assert_eq!(written(|out| ok(totals.payable_rounding_amount(out))), "0");
    assert_eq!(written(|out| ok(totals.payable_amount(out))), "231.15");
    assert_eq!(
        SignedInvoice::from_file(b"/missing/invoice.xml")
            .err()
            .unwrap()
            .code(),
        6
    );
}

#[test]
fn deep_recognized_xml_returns_binding_errors_before_model_recursion() {
    let source = std::str::from_utf8(INVOICE).unwrap();
    for depth in [128, 129, 50_000] {
        let xml = source.replace(
            "</Invoice>",
            &format!(
                "{}{}</Invoice>",
                "<cac:Party>".repeat(depth - 1),
                "</cac:Party>".repeat(depth - 1)
            ),
        );
        if depth == 128 {
            let finalized = ok(FinalizedInvoice::from_xml(xml.as_bytes()));
            assert_eq!(written(|out| ok(ok(finalized.data()).id(out))), "SME00010");
            assert!(SignedInvoice::from_xml(xml.as_bytes()).is_err());
            let signer = fatoora_core::invoice::sign::InvoiceSigner::from_der(
                include_bytes!(
                    "../../fatoora-core/tests/fixtures/sdk-parity/credentials/certificate.der"
                ),
                include_bytes!(
                    "../../fatoora-core/tests/fixtures/sdk-parity/credentials/private-key.der"
                ),
            )
            .unwrap();
            let xml = signer.sign_xml(&xml).unwrap();
            let signed = ok(SignedInvoice::from_xml(xml.as_bytes()));
            assert_eq!(written(|out| ok(signed.xml(out))), xml);
        } else {
            for error in [
                FinalizedInvoice::from_xml(xml.as_bytes())
                    .err()
                    .expect("depth limit"),
                SignedInvoice::from_xml(xml.as_bytes())
                    .err()
                    .expect("depth limit"),
            ] {
                assert!(written(|out| error.message(out)).contains("XML depth"));
                let details: serde_json::Value =
                    serde_json::from_str(&written(|out| error.details_json(out))).unwrap();
                assert_eq!(details["type"], "xml_parse");
            }
        }
    }
    assert!(FinalizedInvoice::from_xml(INVOICE).is_ok());
    assert!(SignedInvoice::from_xml(INVOICE).is_ok());
}

// Stands in for an HSM: signs the 32-byte prehash as-is.
fn hsm_sign(prehash: &[u8]) -> k256::ecdsa::Signature {
    use k256::ecdsa::signature::hazmat::PrehashSigner;
    use k256::pkcs8::DecodePrivateKey;
    let key = k256::ecdsa::SigningKey::from_pkcs8_der(KEY).unwrap();
    key.sign_prehash(prehash).unwrap()
}

#[test]
fn certificate_exposes_zatca_metadata_and_round_trips() {
    let certificate = ok(FfiCertificate::from_der(CERT));
    assert_eq!(certificate.to_der().as_slice(), CERT);
    let pem = written(|out| ok(certificate.to_pem(out)));
    let reparsed = ok(FfiCertificate::from_pem(pem.as_bytes()));
    assert_eq!(reparsed.to_der().as_slice(), CERT);
    assert!(written(|out| ok(certificate.issuer(out))).contains("PRZEINVOICESCA4-CA"));
    assert!(written(|out| ok(certificate.subject(out))).contains("CN=TST-"));
    assert!(!written(|out| ok(certificate.serial_number(out))).is_empty());
    assert_eq!(
        written(|out| ok(certificate.not_after(out))),
        "2029-01-09T09:19:30+00:00"
    );
    assert!(written(|out| ok(certificate.not_before(out))).starts_with("2024-01-11"));
    let mut present = None;
    let vat = written(|out| present = certificate.vat_number(out));
    assert_eq!((present, vat.as_str()), (Some(()), "399999999900003"));
    let flags = written(|out| present = certificate.invoice_types(out));
    assert_eq!((present, flags.as_str()), (Some(()), "1100"));
    assert!(certificate.permits_standard_invoices() && certificate.permits_simplified_invoices());
    assert!(FfiCertificate::from_der(b"junk").is_err());
    assert!(FfiCertificate::from_pem(b"junk\0").is_err());
}

#[test]
fn credentials_give_the_certificate_of_their_token() {
    use fatoora_ffi::api::ffi::{ComplianceCsid, ProductionCsid};
    const TOKEN: &str = include_str!("../../fatoora-core/tests/fixtures/certs/zatca_cert_b64.txt");
    let env = || Environment::NonProduction;
    let token = TOKEN.trim().as_bytes();
    let compliance = ok(ComplianceCsid::new(env(), None, token, b"secret"));
    let production = ok(ProductionCsid::new(env(), None, token, b"secret"));
    let (key, other) = (ok(SigningKey::from_der(KEY)), ok(SigningKey::generate()));
    for certificate in [
        ok(compliance.certificate()),
        ok(production.certificate()),
        ok(FfiCertificate::from_binary_security_token(token)),
    ] {
        assert_eq!(certificate.to_der().as_slice(), CERT);
        ok(InvoiceSigner::new(&certificate, &key));
        assert!(InvoiceSigner::new(&certificate, &other).is_err());
    }

    let bad = b"opaque-token";
    for error in [
        ok(ComplianceCsid::new(env(), None, bad, b"secret"))
            .certificate()
            .err(),
        ok(ProductionCsid::new(env(), None, bad, b"secret"))
            .certificate()
            .err(),
        FfiCertificate::from_binary_security_token(bad).err(),
    ] {
        let error = error.unwrap();
        assert_eq!(error.code(), 1);
        assert_eq!(
            written(|out| error.details_json(out)),
            r#"{"reason":"invalid_base64","type":"binary_security_token"}"#
        );
        assert!(!written(|out| error.message(out)).contains("opaque-token"));
    }
    let not_text = FfiCertificate::from_binary_security_token(&[0xff])
        .err()
        .unwrap();
    assert_eq!(not_text.code(), 1);
}

#[test]
fn public_keys_parse_every_supported_encoding() {
    use k256::pkcs8::{DecodePrivateKey, EncodePublicKey, LineEnding};
    let key = k256::ecdsa::SigningKey::from_pkcs8_der(KEY).unwrap();
    let verifying = key.verifying_key();
    assert!(PublicKey::from_spki_der(verifying.to_public_key_der().unwrap().as_bytes()).is_ok());
    let pem = verifying.to_public_key_pem(LineEnding::LF).unwrap();
    assert!(PublicKey::from_spki_pem(pem.as_bytes()).is_ok());
    assert!(PublicKey::from_sec1(&verifying.to_sec1_bytes()).is_ok());
    assert!(PublicKey::from_sec1(&[4; 10]).is_err());
    assert!(PublicKey::from_spki_der(b"junk").is_err());
    assert!(PublicKey::from_spki_pem(b"junk").is_err());
}

#[test]
fn a_certificate_gives_a_public_key_that_outlives_it() {
    const P256: &[u8] =
        include_bytes!("../../fatoora-core/tests/fixtures/certs/synthetic_p256.pem");
    let certificate = ok(FfiCertificate::from_der(CERT));
    let key = ok(certificate.public_key());
    drop(certificate);
    let spki = key.to_spki_der();
    let pem = written(|out| ok(key.to_spki_pem(out)));
    let point = key.to_sec1();
    // PKCS#8 for secp256k1 ends with the 65-byte uncompressed public point.
    assert_eq!(point.as_slice(), &KEY[KEY.len() - 65..]);
    for read_back in [
        ok(PublicKey::from_spki_der(spki.as_slice())),
        ok(PublicKey::from_spki_pem(pem.as_bytes())),
        ok(PublicKey::from_sec1(point.as_slice())),
    ] {
        assert_eq!(read_back.to_spki_der().as_slice(), spki.as_slice());
    }

    let error = ok(FfiCertificate::from_pem(P256))
        .public_key()
        .err()
        .unwrap();
    assert_eq!(error.code(), 1);
    let details = written(|out| error.details_json(out));
    assert!(details.contains(r#""type":"unsupported_key""#), "{details}");
}

#[test]
fn signer_new_validates_the_key_pair_and_exposes_its_certificate() {
    let certificate = ok(FfiCertificate::from_der(CERT));
    let key = ok(SigningKey::from_der(KEY));
    let signer = ok(InvoiceSigner::new(&certificate, &key));
    assert_eq!(signer.certificate().to_der().as_slice(), CERT);
    let other = ok(SigningKey::generate());
    assert_eq!(
        InvoiceSigner::new(&certificate, &other)
            .err()
            .map(|e| e.code()),
        Some(1)
    );
}

/// Two signings of one invoice differ only in the time. The QR code has everything else.
fn qr_code(invoice: &SignedInvoice) -> String {
    written(|out| ok(invoice.qr_code(out)))
}

#[test]
fn two_phase_invoice_signing_matches_software_signing_and_consumes() {
    let certificate = ok(FfiCertificate::from_der(CERT));
    let signer = ok(InvoiceSigner::from_der(CERT, KEY));
    let invoice = ok(FinalizedInvoice::from_xml(INVOICE));
    let mut pending = ok(invoice.begin_signing(&certificate));
    let prehash = pending.prehash().to_vec();
    assert_eq!(prehash.len(), 32);
    assert_eq!(pending.prehash_copy().as_ref(), prehash.as_slice());
    assert_eq!(pending.prehash_bytes().as_slice(), prehash.as_slice());
    let signature = hsm_sign(&prehash);
    let signed = ok(pending.finish_raw(&signature.to_bytes()));
    // Consumed: a second finish fails, but the prehash stays readable.
    assert_eq!(
        pending
            .finish_der(signature.to_der().as_bytes())
            .err()
            .map(|e| e.code()),
        Some(1)
    );
    assert_eq!(pending.prehash(), prehash.as_slice());

    let mut copy = ok(FinalizedInvoice::from_xml(INVOICE));
    let software = ok(signer.sign(&mut copy));
    assert_eq!(qr_code(&signed), qr_code(&software));

    // begin_signing borrows: the original invoice can be prepared again.
    let mut again = ok(invoice.begin_signing(&certificate));
    assert_eq!(again.prehash(), prehash.as_slice());
    assert!(again.finish_der(b"not der").is_err());
    let mut at = ok(invoice.begin_signing_at(&certificate, b"2026-12-23T12:00:00Z"));
    assert!(at.finish_der(signature.to_der().as_bytes()).is_ok());
    assert!(invoice.begin_signing_at(&certificate, b"soon").is_err());
}

#[test]
fn two_phase_xml_signing_matches_sign_xml() {
    let certificate = ok(FfiCertificate::from_der(CERT));
    let signer = ok(InvoiceSigner::from_der(CERT, KEY));
    let read = |xml: String| {
        let signed = ok(SignedInvoice::from_xml(xml.as_bytes()));
        qr_code(&signed)
    };
    let expected = read(written(|out| ok(signer.sign_xml(INVOICE, out))));
    let mut pending = ok(Xml::begin_signing(INVOICE, &certificate));
    assert_eq!(pending.prehash_copy().as_ref(), pending.prehash());
    assert_eq!(pending.prehash_bytes().as_slice(), pending.prehash());
    let signature = hsm_sign(pending.prehash());
    assert_eq!(
        read(written(|out| ok(
            pending.finish_der(signature.to_der().as_bytes(), out)
        ))),
        expected
    );
    written(|out| assert!(pending.finish_raw(&signature.to_bytes(), out).is_err()));
    let mut at = ok(Xml::begin_signing_at(
        INVOICE,
        &certificate,
        b"2026-12-23T12:00:00Z",
    ));
    assert_eq!(
        read(written(|out| ok(at.finish_raw(&signature.to_bytes(), out)))),
        expected
    );
    assert!(Xml::begin_signing(b"<broken", &certificate).is_err());
    assert!(Xml::begin_signing_at(INVOICE, &certificate, b"later").is_err());
}

#[test]
fn two_phase_csr_matches_the_software_csr() {
    use k256::pkcs8::{DecodePrivateKey, EncodePublicKey};
    let config = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../fatoora-core/tests/fixtures/csr-configs/csr-config-example-EN.properties"
    ))
    .unwrap();
    let properties = ok(CsrProperties::from_str(&config));
    let key = k256::ecdsa::SigningKey::from_pkcs8_der(KEY).unwrap();
    let spki = key.verifying_key().to_public_key_der().unwrap();
    let public = ok(PublicKey::from_spki_der(spki.as_bytes()));
    let mut pending = ok(properties.begin_signing(&public, Environment::Production));
    assert_eq!(pending.prehash_copy().as_ref(), pending.prehash());
    assert_eq!(pending.prehash_bytes().as_slice(), pending.prehash());
    let signature = hsm_sign(pending.prehash());
    let csr = ok(pending.finish_der(signature.to_der().as_bytes()));
    assert!(pending.finish_raw(&signature.to_bytes()).is_err());
    let software_key = ok(SigningKey::from_der(KEY));
    let software = ok(properties.build(&software_key, Environment::Production));
    assert_eq!(
        ok(csr.to_der()).as_slice(),
        ok(software.to_der()).as_slice()
    );
    let mut raw = ok(properties.begin_signing(&public, Environment::Production));
    assert!(raw.finish_raw(&hsm_sign(raw.prehash()).to_bytes()).is_ok());
}

#[test]
fn submission_json_restores_the_exact_invoice() {
    const STORED: &str =
        include_str!("../../fatoora-core/tests/fixtures/submissions/simplified-invoice-0.8.0.json");
    let stored: serde_json::Value = serde_json::from_str(STORED).unwrap();
    let mut invoice = ok(SignedInvoice::from_submission_json(STORED.as_bytes()));
    let json = written(|out| ok(invoice.to_submission_json(out)));
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&json).unwrap(),
        stored
    );
    assert_eq!(
        written(|out| ok(invoice.to_xml_base64(out))),
        stored["invoice"].as_str().unwrap()
    );
    written(|out| ok(invoice.into_xml(out)));
    written(|out| assert!(invoice.to_submission_json(out).is_err()));

    let changed = STORED.replace(stored["uuid"].as_str().unwrap(), "other");
    let error = SignedInvoice::from_submission_json(changed.as_bytes())
        .err()
        .unwrap();
    assert_eq!(error.code(), 1);
    assert_eq!(
        written(|out| error.details_json(out)),
        r#"{"reason":"uuid_mismatch","type":"submission_json"}"#
    );
    let not_text = SignedInvoice::from_submission_json(&[0xff]).err().unwrap();
    assert_eq!(not_text.code(), 1);
}
