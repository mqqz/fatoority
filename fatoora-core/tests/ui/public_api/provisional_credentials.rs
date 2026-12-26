use fatoora_core::api::{ClearanceMode, RenewalOutcome, ZatcaClient};
use fatoora_core::csr::Csr;
use fatoora_core::invoice::SignedInvoice;

async fn misuse(client: ZatcaClient, outcome: RenewalOutcome, invoice: SignedInvoice, csr: Csr) {
    let RenewalOutcome::ComplianceRequired(provisional) = outcome else {
        return;
    };
    // These are what they are for.
    let _ = client.check_invoice_compliance(&invoice, &provisional).await;
    let _ = client.request_production_csid(&provisional).await;
    // Everything below needs production credentials.
    let _ = client
        .report_simplified_invoice(&invoice, &provisional, ClearanceMode::Disabled, None)
        .await;
    let _ = client
        .clear_standard_invoice(&invoice, &provisional, ClearanceMode::Enabled, None)
        .await;
    let _ = client.renew_csid(&provisional, &csr, "123456", None).await;
}

fn main() {}
