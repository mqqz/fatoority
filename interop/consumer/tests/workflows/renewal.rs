//! Workflow 6: new credentials before the old certificate expires, with the function that the
//! guide shows.
use crate::support::*;
use fatoora_core::Timestamp;
use fatoora_core::api::{HttpResponse, ProductionCsid, RenewalOutcome, ZatcaError};
use fatoora_core::csr::SigningKey;
use fatoora_core::invoice::ChainPosition;
use fatoora_core::invoice::sign::InvoiceSigner;
use serde_json::{Value, json};

#[path = "../../../../docs/assets/examples/rust/renewal.rs"]
mod guide;

fn passed() -> Value {
    json!({"validationResults": {"status": "PASS"}})
}

#[tokio::test]
async fn a_renewal_ends_with_credentials_for_the_new_key() -> Result<()> {
    let current = device();
    let key = SigningKey::generate();
    let csr = new_device(&key)?;
    let der = csr.to_der()?;
    let gateway = Gateway::start([
        // The first credentials can only check invoices.
        answer(428, credentials_for(&der, 21, "NOT_COMPLIANT")),
        answer(200, passed()),
        answer(200, credentials_for(&der, 22, "ISSUED")),
    ]);

    let renewed = guide::renew(
        &gateway.client(),
        &current.credentials,
        &csr,
        "123456",
        |compliance| {
            let certificate = compliance.certificate().unwrap();
            let signer = InvoiceSigner::new(certificate, key.clone()).unwrap();
            let sample = sale(SIMPLIFIED, ChainPosition::first())
                .unwrap()
                .build()
                .unwrap();
            vec![sample.sign(&signer).unwrap()]
        },
    )
    .await?;

    assert_eq!(
        gateway.paths(),
        ["/production/csids", COMPLIANCE, "/production/csids"]
    );
    let requests = gateway.requests();
    assert_eq!(requests[0].method, "PATCH");
    // The checks use the provisional credentials, not the current ones.
    assert_ne!(
        requests[0].header("authorization"),
        requests[1].header("authorization")
    );
    assert_eq!(
        requests[1].header("authorization"),
        requests[2].header("authorization")
    );
    assert_eq!(requests[2].json(), json!({"compliance_request_id": "21"}));

    // Inspect the result before the old credentials go.
    let certificate = renewed.certificate()?;
    assert!(certificate.permits_simplified_invoices() && certificate.permits_standard_invoices());
    assert_eq!(
        certificate.vat_number(),
        current.credentials.certificate()?.vat_number()
    );
    assert!(certificate.not_after() > Timestamp::now());
    InvoiceSigner::new(certificate, key)?;
    let old_key_does_not_fit = InvoiceSigner::new(renewed.certificate()?, SigningKey::generate());
    assert!(old_key_does_not_fit.is_err());
    Ok(())
}

/// The program stops between the two halves of a renewal.
#[test]
fn a_renewal_can_go_on_after_a_restart() -> Result<()> {
    let csr = new_device(&SigningKey::generate())?.to_der()?;
    let stored = credentials_for(&csr, 21, "NOT_COMPLIANT").to_string();
    let outcome =
        RenewalOutcome::decode_response(ENV, &HttpResponse::new(428, [], stored.as_bytes()))?;
    let RenewalOutcome::ComplianceRequired(compliance) = outcome else {
        panic!("the credentials are provisional")
    };
    let client = offline_client();
    let request = client.prepare_request_production_csid(&compliance)?;
    let body: Value = serde_json::from_slice(request.request().body())?;
    assert_eq!(body, json!({"compliance_request_id": "21"}));
    Ok(())
}

#[tokio::test]
async fn a_failed_check_leaves_the_current_credentials_in_use() -> Result<()> {
    let current = device();
    let key = SigningKey::generate();
    let csr = new_device(&key)?;
    let gateway = Gateway::start([
        answer(428, credentials_for(&csr.to_der()?, 21, "NOT_COMPLIANT")),
        answer(400, json!({"validationResults": {"status": "ERROR"}})),
    ]);
    let sample = sale(SIMPLIFIED, ChainPosition::first())?
        .build()?
        .sign(&current.signer)?;
    let result: std::result::Result<ProductionCsid, ZatcaError> = guide::renew(
        &gateway.client(),
        &current.credentials,
        &csr,
        "123456",
        |_| vec![sample],
    )
    .await;
    assert_eq!(result.unwrap_err().http_status(), Some(400));
    assert_eq!(gateway.requests().len(), 2);
    Ok(())
}
