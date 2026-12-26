// An Axum service that issues signed ZATCA simplified invoices.
use std::sync::{Arc, Mutex};

use axum::{Json, Router, extract::State, http::StatusCode, routing::post};
use chrono::Utc;
use fatoora_core::invoice::sign::InvoiceSigner;
use fatoora_core::invoice::validation::{Validator, ZatcaValidationOptions};
use fatoora_core::invoice::{
    Address, ChainPosition, CountryCode, InvoiceBuilder, InvoiceSubType, InvoiceType, LineItem,
    OtherId, Party, PaymentMeans, SellerRole, VatCategory, VatId,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

type Error = Box<dyn std::error::Error + Send + Sync>;

#[derive(Deserialize)]
struct SaleLine {
    description: String,
    quantity: String, // Amounts are text, so nothing is rounded on the way in.
    unit_price: String,
}

#[derive(Deserialize)]
struct Sale {
    invoice_id: String,
    lines: Vec<SaleLine>,
}

#[derive(Serialize)]
struct IssuedInvoice {
    invoice_hash: String,
    qr_code: String,
    payable: String,
    xml: String,
}

/// The last invoice this device issued. `ChainPosition` works out the next counter
/// and previous hash from it, but storing it safely is up to you. Keep it in your
/// database, lock the row while you issue an invoice, and update it in the same
/// transaction that stores the invoice.
struct LastInvoice {
    counter: u64,
    hash: String,
}

struct Issuer {
    signer: InvoiceSigner, // Loaded once, not per request.
    /// Only for this example: lost on restart, and not shared between processes.
    last: Mutex<Option<LastInvoice>>,
}

impl Issuer {
    fn issue(&self, sale: &Sale) -> Result<IssuedInvoice, Error> {
        let mut last = self.last.lock().map_err(|_| "an earlier request panicked")?;
        let position = match &*last {
            Some(invoice) => ChainPosition::after(invoice.counter, invoice.hash.parse()?)?,
            None => ChainPosition::first(),
        };
        let address = Address::new(
            CountryCode::parse("SA")?,
            "Riyadh",
            "King Fahd Road",
            "1234",
            "12222",
        )
        .with_additional_number("5678")
        .with_district("Olaya");
        let seller = Party::<SellerRole>::new(
            "Example Store",
            address,
            VatId::parse("399999999900003")?,
            Some(OtherId::with_scheme("7003339333", "CRN")),
        );
        let mut builder = InvoiceBuilder::new(InvoiceType::Tax(InvoiceSubType::Simplified))
            .id(&sale.invoice_id)
            .uuid(Uuid::new_v4().into())
            .issue_datetime(Utc::now().into())
            .currency("SAR".parse()?)
            .chain_position(position.clone())
            .seller(seller)
            .payment_means(PaymentMeans::new("10"))
            .vat_category(VatCategory::Standard);
        for line in &sale.lines {
            builder = builder.line_item(LineItem::new(
                &line.description,
                line.quantity.parse()?,
                "PCE",
                line.unit_price.parse()?,
                "15".parse()?,
                VatCategory::Standard,
            )?);
        }
        let invoice = builder.build()?;
        let payable = invoice.totals().payable_amount().to_string();
        let signed = invoice.sign(&self.signer)?;

        let options = ZatcaValidationOptions {
            previous_invoice_hash: Some(position.previous_invoice_hash().clone()),
            ..Default::default()
        };
        if !Validator::new().validate_zatca(signed.xml(), &options)?.is_valid() {
            return Err("local ZATCA validation failed".into());
        }
        // From here on the invoice has its place, even if ZATCA rejects it later.
        *last = Some(LastInvoice {
            counter: position.invoice_counter(),
            hash: signed.invoice_hash().to_string(),
        });
        Ok(IssuedInvoice {
            invoice_hash: signed.invoice_hash().to_string(),
            qr_code: signed.qr_code().to_string(),
            payable,
            xml: signed.xml().to_string(),
        })
    }
}

async fn issue_invoice(
    State(issuer): State<Arc<Issuer>>,
    Json(sale): Json<Sale>,
) -> Result<Json<IssuedInvoice>, (StatusCode, String)> {
    // Signing and validating are CPU work, so keep them off the async threads.
    tokio::task::spawn_blocking(move || issuer.issue(&sale))
        .await
        .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?
        .map(Json)
        .map_err(|error| (StatusCode::UNPROCESSABLE_ENTITY, error.to_string()))
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    let issuer = Arc::new(Issuer {
        signer: InvoiceSigner::from_pem(
            &std::fs::read_to_string("certificate.pem")?,
            &std::fs::read_to_string("private-key.pem")?,
        )?,
        last: Mutex::new(None),
    });
    let app = Router::new().route("/invoices", post(issue_invoice)).with_state(issuer);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app).await?;
    Ok(())
}
