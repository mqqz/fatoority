//! The credentials of `RenewalOutcome::ComplianceRequired` cannot report, clear or renew.
//!
//! `submits` and `renews` infer the credentials a method takes. A wrong argument to the
//! method itself makes the compiler quote library source, which differs between Rust
//! versions. The async methods pass their credentials to these.
use fatoora_core::api::*;
use fatoora_core::{csr::Csr, invoice::SignedInvoice};

type Submit<C, R> = fn(&ZatcaClient, &SignedInvoice, &C, ClearanceMode, Option<&str>) -> R;
type Renew<C, R> = fn(&ZatcaClient, &C, &Csr, &str, Option<&str>) -> R;

fn submits<C, R>(_: Submit<C, R>) -> fn(&C) {
    |_| {}
}

fn renews<C, R>(_: Renew<C, R>) -> fn(&C) {
    |_| {}
}

fn misuse(client: ZatcaClient, invoice: SignedInvoice, outcome: RenewalOutcome) {
    let RenewalOutcome::ComplianceRequired(provisional) = outcome else {
        return;
    };
    // What they are for.
    let _ = client.prepare_check_invoice_compliance(&invoice, &provisional);
    let _ = client.prepare_request_production_csid(&provisional);

    // These need production credentials.
    let report = submits(ZatcaClient::prepare_report_simplified_invoice);
    report(&provisional);
    let clear = submits(ZatcaClient::prepare_clear_standard_invoice);
    clear(&provisional);
    let renew = renews(ZatcaClient::prepare_renew_csid);
    renew(&provisional);
}

fn main() {}
