use fatoora_core::api::{ClearanceMode, ProductionCsid, ValidationResponse, ZatcaClient, ZatcaError};
use fatoora_core::csr::{Csr, SigningKey};
use fatoora_core::invoice::{FinalizedInvoice, SignedInvoice, sign::InvoiceSigner};

// --8<-- [start:onboard]
pub async fn onboard(
    client: &ZatcaClient,
    csr: &Csr,
    key: &SigningKey,
    otp: &str,
    samples: Vec<FinalizedInvoice>,
) -> Result<ProductionCsid, fatoora_core::Error> {
    let compliance = client.request_compliance_csid(csr, otp).await?;
    let signer = InvoiceSigner::new(compliance.certificate()?, key.clone())?;
    for sample in samples {
        let invoice = sample.sign(&signer)?;
        client.check_invoice_compliance(&invoice, &compliance).await?.ensure_accepted()?;
    }
    Ok(client.request_production_csid(&compliance).await?)
}
// --8<-- [end:onboard]

// --8<-- [start:signer]
/// Signs real invoices with the certificate in the final credentials.
pub fn signer(credentials: &ProductionCsid, key: SigningKey) -> Result<InvoiceSigner, fatoora_core::Error> {
    let certificate = credentials.certificate()?;
    println!("Renew before {}", certificate.not_after());
    Ok(InvoiceSigner::new(certificate, key)?)
}
// --8<-- [end:signer]

// --8<-- [start:clear]
/// Returns the cleared XML, which is the invoice to give the buyer.
/// `None` means that ZATCA accepted the invoice, but did not return it. Look for the cleared
/// invoice in an earlier response. Do not give the buyer the XML you sent.
pub async fn clear(
    client: &ZatcaClient,
    invoice: &SignedInvoice,
    credentials: &ProductionCsid,
) -> Result<Option<String>, ZatcaError> {
    let response = client
        .clear_standard_invoice(invoice, credentials, ClearanceMode::Enabled, Some("en"))
        .await?;
    response.ensure_accepted()?;
    if response.cleared_invoice_base64().is_none() {
        return Ok(None);
    }
    Ok(Some(response.match_cleared_invoice(invoice)?.into_xml()))
}
// --8<-- [end:clear]

// --8<-- [start:clear-or-report]
/// Clears a standard invoice, or reports the same one if ZATCA says that clearance is disabled.
pub async fn clear_or_report(
    client: &ZatcaClient,
    invoice: &SignedInvoice,
    credentials: &ProductionCsid,
) -> Result<ValidationResponse, ZatcaError> {
    let cleared = client
        .clear_standard_invoice(invoice, credentials, ClearanceMode::Enabled, Some("en"))
        .await;
    let response = match cleared {
        Err(ZatcaError::ClearanceDisabled(_)) => {
            client.report_standard_invoice(invoice, credentials, Some("en")).await?
        }
        result => result?,
    };
    response.ensure_accepted()?;
    Ok(response)
}
// --8<-- [end:clear-or-report]
