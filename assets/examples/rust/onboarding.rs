use fatoora_core::api::{ClearanceMode, ProductionCsid, ZatcaClient, ZatcaError};
use fatoora_core::csr::Csr;
use fatoora_core::invoice::SignedInvoice;

// --8<-- [start:onboard]
pub async fn onboard(
    client: &ZatcaClient,
    csr: &Csr,
    otp: &str,
    samples: &[SignedInvoice],
) -> Result<ProductionCsid, ZatcaError> {
    let compliance = client.request_compliance_csid(csr, otp).await?;
    for invoice in samples {
        client.check_invoice_compliance(invoice, &compliance).await?.ensure_accepted()?;
    }
    client.request_production_csid(&compliance).await
}
// --8<-- [end:onboard]

// --8<-- [start:clear]
/// Returns the cleared XML, which is the invoice to give the buyer.
pub async fn clear(
    client: &ZatcaClient,
    invoice: &SignedInvoice,
    credentials: &ProductionCsid,
) -> Result<String, ZatcaError> {
    let response = client
        .clear_standard_invoice(invoice, credentials, ClearanceMode::Enabled, Some("en"))
        .await?;
    response.ensure_accepted()?;
    response.cleared_invoice_xml()?.ok_or_else(|| ZatcaError::ClearedInvoice {
        http_status: response.http_status(),
        message: "ZATCA returned no cleared invoice: use the one stored the first time".into(),
    })
}
// --8<-- [end:clear]
