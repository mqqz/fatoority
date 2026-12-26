mod common;

use base64ct::{Base64, Encoding};
use fatoora_core::api::{
    ClearanceMode, ClearanceStatus, ClearedInvoiceProblem, CsidCredentials, InvoiceOutcome,
    ProductionCsid, RenewalOutcome, ReportingStatus, ZatcaClient, ZatcaError,
};
use fatoora_core::certificate::Certificate;
use fatoora_core::config::{Config, Environment};
use fatoora_core::csr::Csr;
use fatoora_core::csr::{CsrProperties, SigningKey};
use fatoora_core::invoice::SignedInvoice;
use fatoora_core::invoice::sign::InvoiceSigner;
use std::path::Path;

fn signer_for<T>(credentials: &CsidCredentials<T>, key: &SigningKey) -> InvoiceSigner {
    let certificate = credentials.certificate().expect("certificate in the token");
    InvoiceSigner::new(certificate, key.clone()).expect("signer")
}

fn should_skip_network_tests() -> bool {
    match std::env::var("SKIP_ZATCA_LIVE_API") {
        Ok(value) => {
            let value = value.to_ascii_lowercase();
            value == "1" || value == "true" || value == "yes"
        }
        Err(_) => false,
    }
}

#[tokio::test]
async fn post_compliance_csid_sandbox() {
    if should_skip_network_tests() {
        return;
    }
    let otp = "123345";
    let csr_path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/csrs/test_zatca_en1.csr");
    let csr_b64 = std::fs::read_to_string(csr_path).expect("read CSR");
    let csr_der = Base64::decode_vec(csr_b64.trim()).expect("decode CSR base64");
    let csr = Csr::from_der(&csr_der).expect("parse CSR");

    let client = ZatcaClient::new(Config::default()).expect("client builds");

    let response = client
        .request_compliance_csid(&csr, otp)
        .await
        .expect("CSID request succeeds");
    assert!(
        !response.binary_security_token().is_empty(),
        "empty binary_security_token. response: {:?}",
        response
    );
    assert!(
        !response.secret().is_empty(),
        "empty secret. response: {:?}",
        response
    );
}

#[tokio::test]
async fn post_production_csid_sandbox() {
    if should_skip_network_tests() {
        return;
    }
    let otp = "123345";
    let csr_path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/csrs/test_zatca_en1.csr");
    let csr_b64 = std::fs::read_to_string(csr_path).expect("read CSR");
    let csr_der = Base64::decode_vec(csr_b64.trim()).expect("decode CSR base64");
    let csr = Csr::from_der(&csr_der).expect("parse CSR");
    let client = ZatcaClient::new(Config::default()).expect("client builds");
    let compliance_response = client
        .request_compliance_csid(&csr, otp)
        .await
        .expect("CSID request succeeds");
    println!("Compliance CSID Response: {:?}", compliance_response);
    let production_response = client
        .request_production_csid(&compliance_response)
        .await
        .expect("Production CSID request succeeds");
    println!("Production CSID Response: {:?}", production_response);
    // The sandbox does not issue production certificates. It gives everyone the sample of
    // the ZATCA SDK, so its public key is the only one that matches, not the CSR's.
    let sample = include_str!("fixtures/certs/zatca_cert_b64.txt");
    assert_eq!(
        production_response.certificate().expect("certificate"),
        Certificate::from_binary_security_token(sample.trim()).expect("sample certificate")
    );
    assert!(
        !production_response.binary_security_token().is_empty(),
        "empty binary_security_token. response: {:?}",
        production_response
    );
    assert!(
        !production_response.secret().is_empty(),
        "empty secret. response: {:?}",
        production_response
    );
}

#[tokio::test]
async fn check_compliance_with_live_ccsid() {
    if should_skip_network_tests() {
        return;
    }
    let otp = "123345";
    let config_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/csr-configs/csr-config-example-EN.properties");
    let csr_props = std::fs::read_to_string(&config_path).expect("read csr config");
    let csr_config = csr_props.parse::<CsrProperties>().expect("csr config");
    let signer_key = SigningKey::generate();
    let csr = csr_config
        .build(&signer_key, Environment::NonProduction)
        .expect("csr build");
    let client = ZatcaClient::new(Config::default()).expect("client");
    let ccsid_response = client
        .request_compliance_csid(&csr, otp)
        .await
        .expect("csid response");

    let signer = signer_for(&ccsid_response, &signer_key);
    let signed_invoice = common::dummy_finalized_invoice()
        .sign(&signer)
        .expect("sign invoice with live csid");
    let compliance_response = client
        .check_invoice_compliance(&signed_invoice, &ccsid_response)
        .await
        .expect("report signed invoice");
    assert_eq!(
        compliance_response.reporting_status(),
        Some(&ReportingStatus::Reported),
        "invoice not reported successfully"
    );
}

#[tokio::test]
async fn report_invoice_with_live_pcsid() {
    if should_skip_network_tests() {
        return;
    }
    // csr generation
    let config_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/csr-configs/csr-config-example-EN.properties");
    let csr_props = std::fs::read_to_string(&config_path).expect("read csr config");
    let csr_config = csr_props.parse::<CsrProperties>().expect("csr config");

    let key_path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/pkeys/test_zatca_pkey.der");
    let zatca_pkey = SigningKey::from_der(&std::fs::read(key_path).unwrap()).unwrap();
    let csr = csr_config
        .build(&zatca_pkey, Environment::NonProduction)
        .unwrap();

    // now we obtain the ccsids
    let otp = "123345";
    let client = ZatcaClient::new(Config::default()).expect("client");
    let ccsid_response = client
        .request_compliance_csid(&csr, otp)
        .await
        .expect("csid response");

    let signer = signer_for(&ccsid_response, &zatca_pkey);
    let signed_invoice = common::dummy_finalized_invoice()
        .sign(&signer)
        .expect("sign invoice with live csid");

    let compliance_response = client
        .check_invoice_compliance(&signed_invoice, &ccsid_response)
        .await
        .expect("report signed invoice");
    assert_eq!(
        compliance_response.reporting_status(),
        Some(&ReportingStatus::Reported),
        "Compliance check failed!"
    );
    let pcsid_response = client
        .request_production_csid(&ccsid_response)
        .await
        .expect("csid response");
    let signer = signer_for(&pcsid_response, &zatca_pkey);
    let signed_invoice = common::dummy_finalized_invoice()
        .sign(&signer)
        .expect("sign invoice with live csid");

    let reporting_response = client
        .report_simplified_invoice(
            &signed_invoice,
            &pcsid_response,
            ClearanceMode::Disabled,
            None,
        )
        .await
        .expect("report signed invoice");
    println!(
        "Invoice reporting errors: {:#?}",
        reporting_response.validation_results()
    );
    assert_eq!(
        reporting_response.reporting_status(),
        Some(&ReportingStatus::Reported),
        "invoice not reported successfully"
    );
}

#[tokio::test]
async fn renew_csid_sandbox_skips_compliance_checks() {
    if should_skip_network_tests() {
        return;
    }
    let otp = "123456";
    let config_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/csr-configs/csr-config-example-EN.properties");
    let csr_props = std::fs::read_to_string(&config_path).expect("read csr config");
    let csr_config = csr_props.parse::<CsrProperties>().expect("csr config");

    let key_path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/pkeys/test_zatca_pkey.der");
    let zatca_pkey = SigningKey::from_der(&std::fs::read(key_path).unwrap()).unwrap();
    let csr = csr_config
        .build(&zatca_pkey, Environment::NonProduction)
        .unwrap();
    let client = ZatcaClient::new(Config::default()).expect("client");

    let ccsid_response = client
        .request_compliance_csid(&csr, otp)
        .await
        .expect("csid response");
    let pcsid_response = client
        .request_production_csid(&ccsid_response)
        .await
        .expect("pcsid response");

    // Send the prepared request, to compare the raw answer with the recorded one.
    let prepared = client
        .prepare_renew_csid(&pcsid_response, &csr, otp, None)
        .expect("prepare renewal");
    let request = prepared.request();
    let mut builder = reqwest::Client::new()
        .request(request.method().parse().unwrap(), request.url())
        .body(request.body().to_vec());
    for (name, value) in request.headers() {
        builder = builder.header(name, value);
    }
    let response = builder.send().await.expect("renewal response");
    let status = response.status().as_u16();
    let body = response.bytes().await.expect("renewal body");
    // The sandbox answers 200 `ISSUED`; simulation and production answer 428.
    let RenewalOutcome::Renewed(renewed) = prepared.decode(status, &body).expect("renew csid")
    else {
        panic!("sandbox renewal required compliance checks");
    };
    assert!(renewed.request_id().is_some());
    // Another sample certificate, for a key we do not have, so it cannot sign here.
    renewed.certificate().expect("certificate in the token");

    let recorded: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/renewal/responses.json")).unwrap();
    let recorded = &recorded["sandbox"]["renewed"];
    let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let fields = |body: &serde_json::Value| -> Vec<String> {
        body.as_object().unwrap().keys().cloned().collect()
    };
    assert_eq!(recorded["status"], status);
    assert_eq!(fields(&recorded["body"]), fields(&body));
    assert_eq!(
        recorded["body"]["dispositionMessage"],
        body["dispositionMessage"]
    );
}

/// A client of the sandbox, its production credentials, and a standard invoice signed with them.
async fn sandbox_standard_invoice() -> (ZatcaClient, ProductionCsid, SignedInvoice) {
    let config_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/csr-configs/csr-config-example-EN.properties");
    let csr_props = std::fs::read_to_string(&config_path).expect("read csr config");
    let csr_config = csr_props.parse::<CsrProperties>().expect("csr config");

    let key_path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/pkeys/test_zatca_pkey.der");
    let zatca_pkey = SigningKey::from_der(&std::fs::read(key_path).unwrap()).unwrap();
    let csr = csr_config
        .build(&zatca_pkey, Environment::NonProduction)
        .unwrap();

    let otp = "123345";
    let client = ZatcaClient::new(Config::default()).expect("client");
    let ccsid_response = client
        .request_compliance_csid(&csr, otp)
        .await
        .expect("csid response");
    let pcsid_response = client
        .request_production_csid(&ccsid_response)
        .await
        .expect("pcsid response");

    let signer = signer_for(&pcsid_response, &zatca_pkey);
    let invoice = {
        use fatoora_core::invoice::{
            Address, CountryCode, InvoiceBuilder, InvoiceSubType, InvoiceType, LineItem, OtherId,
            Party, SellerRole, VatCategory,
        };

        let seller = Party::<SellerRole>::new(
            "Acme Inc",
            Address::new(
                CountryCode::parse("SAU").expect("country code"),
                "Riyadh",
                "King Fahd",
                "1234",
                "12222",
            )
            .with_additional_number("5678")
            .with_district("Olaya"),
            "399999999900003".parse().unwrap(),
            Some(OtherId::with_scheme("7003339333", "CRN")),
        );

        let line_items = vec![
            LineItem::new(
                "Item",
                fatoora_core::Decimal::parse("1.0").unwrap(),
                "PCE",
                fatoora_core::Decimal::parse("100.0").unwrap(),
                fatoora_core::Decimal::parse("15.0").unwrap(),
                VatCategory::Standard,
            )
            .unwrap(),
        ];

        let mut builder = InvoiceBuilder::new(InvoiceType::Tax(InvoiceSubType::Standard));
        builder = builder
            .id("INV-0-1")
            .uuid("8e6000cf-1a98-4174-b3e7-b5d5954bc10d".parse().unwrap())
            .issue_datetime("2024-01-01T12:30:00Z".parse().unwrap())
            .currency("SAR".parse().unwrap())
            .previous_invoice_hash("NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==".parse().unwrap())
            .invoice_counter(0)
            .seller(seller)
            .payment_means(fatoora_core::invoice::PaymentMeans::new("10"))
            .vat_category(VatCategory::Standard);
        for item in line_items {
            builder = builder.line_item(item);
        }
        builder.build().expect("build invoice")
    };

    let signed_invoice = invoice.sign(&signer).expect("sign invoice with live pcsid");
    (client, pcsid_response, signed_invoice)
}

#[tokio::test]
async fn clear_invoice_with_live_pcsid() {
    if should_skip_network_tests() {
        return;
    }
    let (client, pcsid_response, signed_invoice) = sandbox_standard_invoice().await;

    // Send the prepared request, to compare the raw answer with the recorded one.
    let prepared = client
        .prepare_clear_standard_invoice(
            &signed_invoice,
            &pcsid_response,
            ClearanceMode::Enabled,
            None,
        )
        .expect("prepare clearance");
    let request = prepared.request();
    let mut builder = reqwest::Client::new()
        .request(request.method().parse().unwrap(), request.url())
        .body(request.body().to_vec());
    for (name, value) in request.headers() {
        builder = builder.header(name, value);
    }
    let response = builder.send().await.expect("clearance response");
    let status = response.status().as_u16();
    let body = response.bytes().await.expect("clearance body");
    let clearance_response = prepared
        .decode(status, &body)
        .expect("clear signed invoice");
    println!(
        "Invoice clearance errors: {:#?}",
        clearance_response.validation_results()
    );
    assert_eq!(
        clearance_response.clearance_status(),
        Some(&ClearanceStatus::Cleared),
        "invoice not cleared successfully"
    );

    let cleared = clearance_response
        .match_cleared_invoice(&signed_invoice)
        .expect("the cleared invoice is the submitted one");
    // The certificate in the sandbox's answer does not belong to its signature.
    assert!(matches!(
        cleared.verify_signature(),
        Err(ZatcaError::ClearedInvoice {
            problem: ClearedInvoiceProblem::InvalidSignature,
            ..
        })
    ));

    let recorded: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/clearance/sandbox-202.json")).unwrap();
    let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let fields = |body: &serde_json::Value| -> Vec<String> {
        body.as_object().unwrap().keys().cloned().collect()
    };
    assert_eq!(status, 202);
    assert_eq!(fields(&recorded), fields(&body));
}

/// `Clearance-Status: 0` makes the sandbox answer as if ZATCA had disabled clearance.
#[tokio::test]
async fn report_invoice_while_clearance_is_disabled() {
    if should_skip_network_tests() {
        return;
    }
    let (client, credentials, invoice) = sandbox_standard_invoice().await;

    let recorded = include_str!("fixtures/clearance/sandbox-303.json");
    for (language, header) in [(None, "en"), (Some("ar"), "ar")] {
        let request = client
            .prepare_clear_standard_invoice(
                &invoice,
                &credentials,
                ClearanceMode::Disabled,
                language,
            )
            .expect("prepare clearance");
        assert!(
            request
                .request()
                .headers()
                .iter()
                .any(|(name, value)| name == "accept-language" && value == header),
            "{header} is not requested"
        );
        let response = client.send(&request).await.expect("clearance response");
        assert_eq!(response.status(), 303);
        assert_eq!(String::from_utf8_lossy(response.body()), recorded);
        let error = request.decode_response(&response).unwrap_err();
        assert!(
            matches!(error, ZatcaError::ClearanceDisabled(_)),
            "{error:?}"
        );
    }

    let request = client
        .prepare_report_standard_invoice(&invoice, &credentials, None)
        .expect("prepare report");
    let response = client.send(&request).await.expect("report response");
    let reported = request.decode_response(&response).expect("reported");
    assert_eq!(reported.outcome(), InvoiceOutcome::Accepted);
    assert_eq!(
        reported.reporting_status(),
        Some(&ReportingStatus::Reported)
    );
    assert_eq!(reported.clearance_status(), None);
    assert!(matches!(
        reported.match_cleared_invoice(&invoice),
        Err(ZatcaError::ClearedInvoice {
            problem: ClearedInvoiceProblem::NotClearance,
            ..
        })
    ));

    let recorded: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/clearance/sandbox-reported-202.json")).unwrap();
    let body: serde_json::Value = serde_json::from_slice(response.body()).unwrap();
    let fields = |body: &serde_json::Value| -> Vec<String> {
        body.as_object().unwrap().keys().cloned().collect()
    };
    assert_eq!(response.status(), 202);
    assert_eq!(fields(&recorded), fields(&body));
}
