use fatoora_core::api::{
    ComplianceCsid, ProductionCsid, RenewalOutcome, ZatcaClient, ZatcaError,
};
use fatoora_core::csr::Csr;
use fatoora_core::invoice::SignedInvoice;

// --8<-- [start:renew]
/// Returns the new credentials. Keep using `current` until then.
pub async fn renew(
    client: &ZatcaClient,
    current: &ProductionCsid,
    csr: &Csr,
    otp: &str,
    sign_samples: impl FnOnce(&ComplianceCsid) -> Vec<SignedInvoice>,
) -> Result<ProductionCsid, ZatcaError> {
    let compliance = match client.renew_csid(current, csr, otp, None).await? {
        RenewalOutcome::Renewed(credentials) => return Ok(credentials),
        RenewalOutcome::ComplianceRequired(credentials) => credentials,
    };
    for invoice in sign_samples(&compliance) {
        client
            .check_invoice_compliance(&invoice, &compliance)
            .await?
            .ensure_accepted()?;
    }
    client.request_production_csid(&compliance).await
}
// --8<-- [end:renew]
