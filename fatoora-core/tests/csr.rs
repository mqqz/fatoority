use base64ct::{Base64, Encoding};
use fatoora_core::ErrorKind;
use fatoora_core::config::Environment;
use fatoora_core::csr::{Csr, CsrError, CsrFields, CsrProperties, SigningKey};
use std::path::Path;
use std::str::FromStr;

#[test]
fn csr_templates_remain_noncritical_and_signatures_verify_in_all_environments() {
    use k256::{
        ecdsa::{Signature, VerifyingKey, signature::Verifier},
        pkcs8::DecodePublicKey,
    };
    use x509_cert::{
        der::{Decode, Encode},
        ext::Extensions,
        request::CertReq,
    };

    let properties = CsrProperties::from_str(include_str!(
        "fixtures/csr-configs/csr-config-example-EN.properties"
    ))
    .unwrap();
    let key = SigningKey::generate();
    for (environment, template) in [
        (Environment::NonProduction, "TSTZATCA-Code-Signing"),
        (Environment::Simulation, "PREZATCA-Code-Signing"),
        (Environment::Production, "ZATCA-Code-Signing"),
    ] {
        let csr = properties.build(&key, environment).unwrap();
        let parsed = CertReq::from_der(&csr.to_der().unwrap()).unwrap();
        let public_key =
            VerifyingKey::from_public_key_der(&parsed.info.public_key.to_der().unwrap()).unwrap();
        let signature = Signature::from_der(parsed.signature.as_bytes().unwrap()).unwrap();
        public_key
            .verify(&parsed.info.to_der().unwrap(), &signature)
            .unwrap();

        let extensions: Vec<_> = csr
            .extension_values_der()
            .into_iter()
            .flat_map(|der| Extensions::from_der(&der).unwrap())
            .collect();
        assert_eq!(extensions.len(), 2);
        let template_extension = extensions
            .iter()
            .find(|extension| extension.extn_id.to_string() == "1.3.6.1.4.1.311.20.2")
            .unwrap();
        assert!(!template_extension.critical);
        assert_eq!(
            String::from_der(template_extension.extn_value.as_bytes()).unwrap(),
            template
        );
        let san = extensions
            .iter()
            .find(|extension| extension.extn_id.to_string() == "2.5.29.17")
            .unwrap();
        assert!(!san.critical);
    }
}

fn fields() -> CsrFields {
    CsrFields {
        common_name: "Device".into(),
        serial_number: "1-TST|2-TST|3-123".into(),
        organization_identifier: "399999999900003".into(),
        organization_unit_name: "Branch".into(),
        organization_name: "Company".into(),
        country_name: "SA".into(),
        invoice_type: "1100".into(),
        location_address: "Riyadh".into(),
        industry_business_category: "Supply".into(),
    }
}

#[test]
fn named_fields_match_the_properties_file() {
    let source = include_str!("fixtures/csr-configs/csr-config-example-EN.properties");
    let value = |key: &str| {
        source
            .lines()
            .find_map(|line| line.strip_prefix(&format!("{key}=")))
            .unwrap()
            .to_owned()
    };
    let named = CsrProperties::new(CsrFields {
        common_name: value("csr.common.name"),
        serial_number: value("csr.serial.number"),
        organization_identifier: value("csr.organization.identifier"),
        organization_unit_name: value("csr.organization.unit.name"),
        organization_name: value("csr.organization.name"),
        country_name: value("csr.country.name"),
        invoice_type: value("csr.invoice.type"),
        location_address: value("csr.location.address"),
        industry_business_category: value("csr.industry.business.category"),
    })
    .unwrap();
    assert_eq!(named, CsrProperties::from_str(source).unwrap());
}

#[test]
fn validation_errors_name_the_failing_field() {
    type Case = (&'static str, fn(&mut CsrFields), &'static str);
    let cases: [Case; 11] = [
        (
            "common_name",
            |f| f.common_name = " ".into(),
            "common_name must be non-empty",
        ),
        (
            "serial_number",
            |f| f.serial_number = "1_TST".into(),
            "Invalid serial_number",
        ),
        (
            "organization_identifier",
            |f| f.organization_identifier.clear(),
            "must be non-empty",
        ),
        (
            "organization_unit_name",
            |f| f.organization_unit_name = "a<b".into(),
            "Invalid",
        ),
        (
            "organization_name",
            |f| f.organization_name = "A&B".into(),
            "Invalid",
        ),
        ("country_name", |f| f.country_name = "SAU".into(), "alpha-2"),
        ("country_name", |f| f.country_name = "S1".into(), "alpha-2"),
        (
            "invoice_type",
            |f| f.invoice_type = "1020".into(),
            "four binary digits",
        ),
        (
            "invoice_type",
            |f| f.invoice_type.clear(),
            "must be non-empty",
        ),
        (
            "location_address",
            |f| f.location_address = "#1".into(),
            "Invalid",
        ),
        (
            "industry_business_category",
            |f| f.industry_business_category.clear(),
            "non-empty",
        ),
    ];
    for (field, edit, message) in cases {
        let mut input = fields();
        edit(&mut input);
        match CsrProperties::new(input).unwrap_err() {
            CsrError::Validation {
                field: actual,
                message: text,
            } => {
                assert_eq!(actual, field);
                assert!(text.contains(message), "{field}: {text}");
            }
            other => panic!("{field}: unexpected {other:?}"),
        }
    }
}

/// Issue 155: ZATCA refuses these, which costs a one-time password.
#[test]
fn the_formats_of_the_guideline_are_checked() {
    fn refused(edit: fn(&mut CsrFields)) -> (&'static str, String) {
        let mut input = fields();
        edit(&mut input);
        match CsrProperties::new(input) {
            Err(CsrError::Validation { field, message }) => (field, message),
            other => panic!("unexpected {other:?}"),
        }
    }
    for edit in [
        (|f| f.organization_identifier = "12".into()) as fn(&mut CsrFields),
        |f| f.organization_identifier = "39999999990000".into(),
        |f| f.organization_identifier = "3999999999000033".into(),
        |f| f.organization_identifier = "299999999900003".into(),
        |f| f.organization_identifier = "399999999900002".into(),
        |f| f.organization_identifier = "3999999999000a3".into(),
        // Not ASCII digits.
        |f| f.organization_identifier = "٣99999999900003".into(),
    ] {
        let (field, message) = refused(edit);
        assert_eq!(field, "organization_identifier");
        assert!(
            message.contains("15-digit VAT registration number"),
            "{message}"
        );
    }
    for edit in [
        (|f| f.serial_number = "nonsense".into()) as fn(&mut CsrFields),
        |f| f.serial_number = "1-TST|2-TST".into(),
        |f| f.serial_number = "1-TST|3-123|2-TST".into(),
        |f| f.serial_number = "1-|2-TST|3-123".into(),
        |f| f.serial_number = "1-TST|2- |3-123".into(),
        |f| f.serial_number = "1-TST|2-TST|3-".into(),
        |f| f.serial_number = " 1-TST|2-TST|3-123".into(),
    ] {
        let (field, message) = refused(edit);
        assert_eq!(field, "serial_number");
        assert!(message.contains("1-<solution name>|2-<model or version>|3-<serial number>"));
    }
    for edit in [
        (|f| f.invoice_type = "0000".into()) as fn(&mut CsrFields),
        |f| f.invoice_type = "0011".into(),
    ] {
        let (field, message) = refused(edit);
        assert_eq!(field, "invoice_type");
        assert!(message.contains("permits no invoice"), "{message}");
    }
    // The 11th digit of the VAT number says that it is a group.
    for edit in [
        (|f| f.organization_identifier = "399999999910003".into()) as fn(&mut CsrFields),
        |f| {
            f.organization_identifier = "399999999910003".into();
            f.organization_unit_name = "399999999".into();
        },
        |f| {
            f.organization_identifier = "399999999910003".into();
            f.organization_unit_name = "39999999990".into();
        },
    ] {
        let (field, message) = refused(edit);
        assert_eq!(field, "organization_unit_name");
        assert!(message.contains("10-digit TIN"), "{message}");
    }

    for accepted in [
        (|f| f.invoice_type = "1000".into()) as fn(&mut CsrFields),
        |f| f.invoice_type = "0100".into(),
        |f| f.invoice_type = "1111".into(),
        |f| f.serial_number = "1-My Solution|2-v1.2|3-ed22f1d8-e6a2-1118".into(),
        // A part can have the separator of the next one in it.
        |f| f.serial_number = "1-A|B|2-C|3-D|E".into(),
        |f| {
            f.organization_identifier = "399999999910003".into();
            f.organization_unit_name = "3999999999".into();
        },
        // Outside a group the unit is any text, also ten digits.
        |f| f.organization_unit_name = "1234567890".into(),
    ] {
        let mut input = fields();
        accepted(&mut input);
        CsrProperties::new(input).unwrap();
    }
}

#[test]
fn test_parse_csr_config() {
    let config_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/csr-configs/csr-config-example-EN.properties");
    let csr_config = CsrProperties::from_file(&config_path).unwrap();
    let env = Environment::from_str("non_production").unwrap();
    let key = SigningKey::generate();
    let csr = csr_config.build(&key, env).unwrap();
    let subject_str = csr.subject_string();
    assert!(subject_str.contains("C=SA"));
    assert!(subject_str.contains("OU=Riyadh Branch"));
    assert!(subject_str.contains("O=Maximum Speed Tech Supply LTD"));
    assert!(subject_str.contains("CN=TST-"));
}

#[test]
fn test_generate_csr() {
    let config_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/csr-configs/csr-config-example-EN.properties");
    let csr_props = std::fs::read_to_string(&config_path).unwrap();
    let csr_config = CsrProperties::from_str(&csr_props).unwrap();

    let env = Environment::from_str("non_production").unwrap();
    let key = SigningKey::generate();
    let csr = csr_config.build(&key, env).unwrap();

    let der = csr.to_der().unwrap();
    assert!(!der.is_empty(), "CSR DER must not be empty");

    let b64 = Base64::encode_string(&der);
    assert!(!b64.is_empty(), "CSR Base64 must not be empty");

    let exts = csr.extension_values_der();

    let mut found_san = false;
    let mut found_template = false;

    const SAN_OID_DER: &[u8] = b"\x06\x03\x55\x1D\x11";
    const TEMPLATE_OID_DER: &[u8] = b"\x2b\x06\x01\x04\x01\x82\x37\x14\x02";

    for encoded in exts {
        if encoded.windows(SAN_OID_DER.len()).any(|w| w == SAN_OID_DER) {
            found_san = true;
        }
        if encoded
            .windows(TEMPLATE_OID_DER.len())
            .any(|w| w == TEMPLATE_OID_DER)
        {
            found_template = true;
        }
        if found_san && found_template {
            break;
        }
    }

    assert!(
        found_san,
        "CSR must include a SubjectAltName extension (OID 2.5.29.17) inside extensionRequest"
    );
    assert!(
        found_template,
        "CSR must include the template name extension (OID 1.3.6.1.4.1.311.20.2)"
    );

    let subject_str = csr.subject_string();
    assert!(
        subject_str.contains("C=SA"),
        "Subject must contain country code 'SA' (got {subject_str})"
    );
    assert!(
        subject_str.contains("CN=TST-"),
        "Subject must contain CN with 'TST-' prefix (got {subject_str})"
    );
}

#[test]
fn config_file_errors_keep_the_source_path_and_line() {
    use fatoora_core::{Error, ErrorKind};
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("device.properties");
    for (contents, kind, expected_type) in [
        (None, ErrorKind::Io, "io"),
        (
            Some("csr.common.name=device\n"),
            ErrorKind::InvalidInput,
            "missing_property",
        ),
        (
            Some("# first line\ncsr.common.name=\\uZZZZ\n"),
            ErrorKind::Parse,
            "properties_parse",
        ),
    ] {
        if let Some(contents) = contents {
            std::fs::write(&path, contents.as_bytes()).unwrap();
        }
        let error: Error = CsrProperties::from_file(&path).unwrap_err().into();
        assert_eq!(error.kind(), kind);
        let details: serde_json::Value = serde_json::from_str(&error.details_json()).unwrap();
        assert_eq!(details["type"], expected_type);
        assert_eq!(details["path"], path.to_str().unwrap());
        if expected_type == "properties_parse" {
            assert_eq!(details["diagnostics"][0]["line"], 2);
        }
        if expected_type == "missing_property" {
            assert_eq!(details["key"], "csr.serial.number");
        }
    }
}

#[test]
fn invalid_csr_fields_are_rejected_before_key_use() {
    let source = include_str!("fixtures/csr-configs/csr-config-example-EN.properties");
    for (key, value) in [
        ("csr.common.name", ""),
        ("csr.common.name", "device!"),
        ("csr.country.name", "SAU"),
        ("csr.invoice.type", "100"),
        ("csr.invoice.type", "1020"),
    ] {
        let properties = source
            .lines()
            .map(|line| {
                if line.starts_with(&format!("{key}=")) {
                    format!("{key}={value}")
                } else {
                    line.to_owned()
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        let error: fatoora_core::Error = CsrProperties::from_str(&properties).unwrap_err().into();
        assert_eq!(error.kind(), fatoora_core::ErrorKind::Validation);
        let details: serde_json::Value = serde_json::from_str(&error.details_json()).unwrap();
        assert_eq!(details["type"], "csr_validation");
    }
}

#[test]
fn csr_names_preserve_literal_delimiters_in_subject_and_san() {
    use x509_cert::{
        der::Decode,
        ext::{
            Extensions,
            pkix::{SubjectAltName, name::GeneralName},
        },
        request::CertReq,
    };
    let key = SigningKey::from_der(include_bytes!(
        "fixtures/sdk-parity/credentials/private-key.der"
    ))
    .unwrap();
    for value in [
        "device,CN=injected",
        "device+CN=injected",
        "branch;OU=other",
        r"device\name",
        " شركة الرياض ",
    ] {
        let properties = CsrProperties::new(CsrFields {
            common_name: value.into(),
            location_address: value.into(),
            ..fields()
        })
        .unwrap();
        let csr = properties.build(&key, Environment::NonProduction).unwrap();
        let parsed = CertReq::from_der(&csr.to_der().unwrap()).unwrap();
        let subject = &parsed.info.subject;
        assert_eq!(
            subject.iter().count(),
            4,
            "subject attributes changed for {value:?}"
        );
        let cn: Vec<_> = subject
            .iter()
            .filter(|attr| attr.oid.to_string() == "2.5.4.3")
            .collect();
        assert_eq!(cn.len(), 1);
        assert_eq!(cn[0].value.value(), value.as_bytes());
        let extensions = csr
            .extension_values_der()
            .into_iter()
            .flat_map(|der| Extensions::from_der(&der).unwrap())
            .collect::<Vec<_>>();
        let san = extensions
            .iter()
            .find(|ext| ext.extn_id.to_string() == "2.5.29.17")
            .unwrap();
        let names = SubjectAltName::from_der(san.extn_value.as_bytes()).unwrap();
        let GeneralName::DirectoryName(name) = &names.0[0] else {
            panic!("expected directory SAN")
        };
        assert_eq!(
            name.iter().count(),
            5,
            "SAN attributes changed for {value:?}"
        );
        let address = name
            .iter()
            .find(|attr| attr.oid.to_string() == "2.5.4.26")
            .unwrap();
        assert_eq!(address.value.value(), value.as_bytes());
    }
}

#[test]
fn signing_key_debug_contains_no_key_material() {
    let key = SigningKey::generate();
    let der = key.to_der().unwrap();
    let der_b64 = Base64::encode_string(&der);
    let pem = key.to_pem().unwrap();
    let scalar = {
        use k256::pkcs8::DecodePrivateKey;
        k256::SecretKey::from_pkcs8_der(&der).unwrap().to_bytes()
    };
    let scalar_hex: String = scalar.iter().map(|b| format!("{b:02x}")).collect();
    let scalar_bytes = format!("{:?}", scalar.as_slice());
    for rendered in [format!("{key:?}"), format!("{key:#?}")] {
        assert!(!rendered.contains(&der_b64), "{rendered}");
        assert!(!rendered.to_lowercase().contains(&scalar_hex), "{rendered}");
        assert!(!rendered.contains(&scalar_bytes), "{rendered}");
        for line in pem.lines().filter(|line| !line.starts_with("-----")) {
            assert!(!rendered.contains(line), "{rendered}");
        }
    }
}

#[test]
fn properties_preserve_validation_failures_when_loaded_from_a_file() {
    let source = include_str!("fixtures/csr-configs/csr-config-example-EN.properties");
    let source = source
        .lines()
        .map(|line| {
            if line.starts_with("csr.invoice.type=") {
                "csr.invoice.type=1020"
            } else {
                line
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("invalid.properties");
    std::fs::write(&path, &source).unwrap();
    for result in [
        CsrProperties::from_str(&source),
        CsrProperties::from_file(&path),
    ] {
        let error: fatoora_core::Error = result.unwrap_err().into();
        assert_eq!(error.kind(), fatoora_core::ErrorKind::Validation);
        let details: serde_json::Value = serde_json::from_str(&error.details_json()).unwrap();
        assert_eq!(
            details,
            serde_json::json!({"type":"csr_validation", "field":"invoice_type", "diagnostics":[{"message":"invoice_type must contain exactly four binary digits"}]})
        );
    }
}

#[test]
fn a_saved_csr_is_read_again() {
    let csr = CsrProperties::new(fields())
        .unwrap()
        .build(&SigningKey::generate(), Environment::NonProduction)
        .unwrap();
    let pem = csr.to_pem().unwrap();
    for text in [
        pem.clone(),
        pem.replace('\n', "\r\n"),
        format!("\n  {pem}\n"),
    ] {
        let read = Csr::from_pem(&text).unwrap();
        assert_eq!(read.to_der().unwrap(), csr.to_der().unwrap());
        assert_eq!(read.to_pem_base64().unwrap(), csr.to_pem_base64().unwrap());
    }

    let key = SigningKey::generate().to_pem().unwrap();
    let not_a_csr =
        pem.lines().next().unwrap().to_owned() + "\nAQID\n" + pem.lines().last().unwrap() + "\n";
    for (text, message) in [
        (
            key.as_str(),
            "expected a CERTIFICATE REQUEST PEM block, got PRIVATE KEY",
        ),
        ("no PEM", "no CERTIFICATE REQUEST PEM block found"),
        (&not_a_csr, "failed to read certificate request"),
    ] {
        let error = Csr::from_pem(text).unwrap_err();
        assert!(matches!(error, CsrError::Decode(_)), "{error:?}");
        assert_eq!(error.kind(), ErrorKind::InvalidInput);
        assert!(error.to_string().contains(message), "{error}");
        assert!(!error.to_string().contains(text), "{error}");
    }

    // The same mistake with DER, and what the bindings see.
    let error = Csr::from_der(b"not a CSR").unwrap_err();
    assert!(matches!(error, CsrError::Decode(_)), "{error:?}");
    assert!(std::error::Error::source(&error).is_some());
    let error = fatoora_core::Error::from(error);
    assert_eq!(error.kind(), ErrorKind::InvalidInput);
    let details: serde_json::Value = serde_json::from_str(&error.details_json()).unwrap();
    assert_eq!(details["type"], "csr_decode");
    assert!(details["diagnostics"][0]["message"].is_string());
}

/// Issue 176: a saved request and a saved key can be checked before the OTP is used.
#[test]
fn a_saved_csr_and_key_show_that_they_belong_together() {
    let key = SigningKey::generate();
    let other = SigningKey::generate();
    let csr = CsrProperties::new(fields())
        .unwrap()
        .build(&key, Environment::NonProduction)
        .unwrap();

    let saved = Csr::from_pem(&csr.to_pem().unwrap()).unwrap();
    let saved_key = SigningKey::from_pem(&key.to_pem().unwrap()).unwrap();
    saved.verify().unwrap();
    assert_eq!(saved.public_key().unwrap(), saved_key.public_key());
    assert_ne!(saved.public_key().unwrap(), other.public_key());
    // The key of the request is that of the certificate that ZATCA issues for it.
    assert_eq!(key.public_key().to_sec1().len(), 65);
}

#[test]
fn a_changed_csr_does_not_verify() {
    let csr = CsrProperties::new(fields())
        .unwrap()
        .build(&SigningKey::generate(), Environment::NonProduction)
        .unwrap();
    let der = csr.to_der().unwrap();

    // One changed byte of the subject. The request still parses.
    let name = b"Company";
    let at = der
        .windows(name.len())
        .position(|window| window == name)
        .expect("the organization name of the fixture");
    let mut changed = der.clone();
    changed[at] = b'c';
    let changed = Csr::from_der(&changed).unwrap();
    let error = changed.verify().unwrap_err();
    assert!(
        matches!(error, CsrError::InvalidSignature { .. }),
        "{error:?}"
    );
    assert_eq!(
        error.to_string(),
        "invalid CSR signature: the request is not signed by the key that it names"
    );
    assert_eq!(error.kind(), ErrorKind::InvalidInput);

    // The public key of another request, with the signature of this one.
    let other = CsrProperties::new(fields())
        .unwrap()
        .build(&SigningKey::generate(), Environment::NonProduction)
        .unwrap();
    let key = csr.public_key().unwrap().to_sec1();
    let other_key = other.public_key().unwrap().to_sec1();
    let at = der
        .windows(key.len())
        .position(|window| window == key)
        .expect("the public key of the request");
    let mut swapped = der.clone();
    swapped[at..at + key.len()].copy_from_slice(&other_key);
    let swapped = Csr::from_der(&swapped).unwrap();
    assert_eq!(swapped.public_key().unwrap(), other.public_key().unwrap());
    assert!(matches!(
        swapped.verify(),
        Err(CsrError::InvalidSignature { .. })
    ));
}

/// A request from ZATCA's SDK, whose signature has the high form of `s`, is valid too.
#[test]
fn a_request_of_another_signer_with_a_high_s_signature_verifies() {
    let der = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/sdk-parity/cases/csr-en-group-production/sdk.csr.der"),
    )
    .unwrap();
    let csr = Csr::from_der(&der).unwrap();
    csr.verify().unwrap();
    csr.public_key().unwrap();
}

/// The library only checks ECDSA with SHA-256, which is what ZATCA takes.
#[test]
fn a_request_with_another_signature_algorithm_does_not_verify() {
    let key = SigningKey::generate();
    let csr = CsrProperties::new(fields())
        .unwrap()
        .build(&key, Environment::NonProduction)
        .unwrap();
    let mut der = csr.to_der().unwrap();
    // ecdsa-with-SHA256 (1.2.840.10045.4.3.2) becomes ecdsa-with-SHA384 (...4.3.3).
    let sha256 = [0x06, 0x08, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x04, 0x03, 0x02];
    let at = der
        .windows(sha256.len())
        .rposition(|window| window == sha256)
        .unwrap();
    der[at + sha256.len() - 1] = 0x03;
    let changed = Csr::from_der(&der).unwrap();
    let error = changed.verify().unwrap_err();
    assert!(
        matches!(error, CsrError::InvalidSignature { .. }),
        "{error:?}"
    );
    assert!(error.to_string().contains("1.2.840.10045.4.3.3"), "{error}");
    // The key is still the one that the request names.
    assert_eq!(changed.public_key().unwrap(), key.public_key());
}

/// A request that can be read, but whose key or signature the library cannot use.
#[test]
fn a_request_with_another_curve_or_a_broken_signature_does_not_verify() {
    let csr = CsrProperties::new(fields())
        .unwrap()
        .build(&SigningKey::generate(), Environment::NonProduction)
        .unwrap();
    let der = csr.to_der().unwrap();

    // secp256k1 (1.3.132.0.10) becomes secp224r1 (1.3.132.0.33) in the public key.
    let curve = [0x06, 0x05, 0x2b, 0x81, 0x04, 0x00, 0x0a];
    let at = der
        .windows(curve.len())
        .position(|window| window == curve)
        .unwrap();
    let mut other_curve = der.clone();
    other_curve[at + curve.len() - 1] = 0x21;
    let changed = Csr::from_der(&other_curve).unwrap();
    assert!(changed.public_key().is_err());
    let error = changed.verify().unwrap_err();
    assert!(error.to_string().contains("public key"), "{error}");

    // The signature is the last bit string: its content is no longer a DER sequence.
    let start = (0..der.len() - 3)
        .rev()
        .find(|&i| {
            der[i] == 0x03 && usize::from(der[i + 1]) == der.len() - i - 2 && der[i + 2] == 0
        })
        .unwrap();
    let mut broken = der.clone();
    assert_eq!(broken[start + 3], 0x30);
    broken[start + 3] = 0x31;
    let error = Csr::from_der(&broken).unwrap().verify().unwrap_err();
    assert!(
        matches!(error, CsrError::InvalidSignature { .. }),
        "{error:?}"
    );
    assert!(error.to_string().contains("malformed"), "{error}");
}
