# Axum

Source: https://docs.fatoority.com/rust/guides/axum/

Issue a signed invoice from a web request. One shared value holds the signer, so the
certificate and key load once. The `Issuer` in this example has no Axum in it, so it works
the same in Actix Web or Rocket.

## Create the project

```sh
cargo new zatca-web && cd zatca-web
cargo add fatoora-core --features uuid
cargo add axum
cargo add uuid --features v4
cargo add serde --features derive
cargo add tokio --features macros,net,rt-multi-thread
```

Then download a practice certificate and key. They are public, so use them only for testing:

```sh
curl -O https://docs.fatoority.com/assets/examples/certificate.pem
curl -O https://docs.fatoority.com/assets/examples/private-key.pem
```

## Add the service

Save this as `src/main.rs` ([download](https://docs.fatoority.com/assets/examples/sdk/rust/axum.rs)):

```rust
// An Axum service that issues signed ZATCA simplified invoices.
use std::sync::{Arc, Mutex};

use axum::{Json, Router, extract::State, http::StatusCode, routing::post};
use fatoora_core::Timestamp;
use fatoora_core::invoice::sign::InvoiceSigner;
use fatoora_core::invoice::validation::Validator;
use fatoora_core::invoice::{
    Address, ChainPosition, InvoiceBuilder, InvoiceSubType, InvoiceType,
    LineItem, OtherId, PaymentMeans, Seller, VatCategory,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

type Error = Box<dyn std::error::Error + Send + Sync>;

#[derive(Deserialize)]
struct SaleLine {
    description: String,
    /// Amounts are text, so nothing is rounded on the way in.
    quantity: String,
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

/// The last invoice this device issued. `ChainPosition` works out the next
/// counter and previous hash from it, but storing it safely is up to you.
/// Keep it in your database, lock the row while you issue an invoice, and
/// update it in the same transaction that stores the invoice.
struct LastInvoice {
    counter: u64,
    hash: String,
}

struct Issuer {
    signer: InvoiceSigner, // Loaded once, not per request.
    /// Only for this example: lost on restart, and not
    /// shared between processes.
    last: Mutex<Option<LastInvoice>>,
}

impl Issuer {
    fn issue(&self, sale: &Sale) -> Result<IssuedInvoice, Error> {
        let mut last =
            self.last.lock().map_err(|_| "an earlier request panicked")?;
        let position = match &*last {
            Some(invoice) => {
                ChainPosition::after(invoice.counter, invoice.hash.parse()?)?
            }
            None => ChainPosition::first(),
        };
        let address = Address::new(
            "SA".parse()?,
            "Riyadh",
            "King Fahd Road",
            "1234",
            "12222",
        )
        .with_additional_number("5678")
        .with_district("Olaya");
        let seller = Seller::new(
            "Example Store",
            address,
            "399999999900003".parse()?, // VAT number
            Some(OtherId::with_scheme("7003339333", "CRN")),
        );
        let mut builder =
            InvoiceBuilder::new(InvoiceType::Tax(InvoiceSubType::Simplified))
                .id(&sale.invoice_id)
                .uuid(Uuid::new_v4().into())
                .issue_datetime(Timestamp::now().into())
                .currency("SAR".parse()?)
                .chain_position(position.clone())
                .seller(seller)
                .payment_means(PaymentMeans::new("10"));
        for line in &sale.lines {
            builder = builder.line_item(LineItem::new(
                &line.description,
                line.quantity.parse()?,
                "PCE",
                line.unit_price.parse()?,
                15.into(),
                VatCategory::Standard,
            )?);
        }
        let invoice = builder.build()?;
        let payable = invoice.totals().payable_amount().to_string();
        let signed = invoice.sign(&self.signer)?;

        // An invoice that fails here was not issued, so the next
        // one can take its place.
        let now = Timestamp::now();
        let issued = Validator::new()
            .validate_for_issuance(&signed, &position, now)?
            .into_invoice();
        // From here on the invoice has its place, even if
        // ZATCA rejects it later.
        *last = Some(LastInvoice {
            counter: position.invoice_counter(),
            hash: issued.invoice_hash().to_string(),
        });
        Ok(IssuedInvoice {
            invoice_hash: issued.invoice_hash().to_string(),
            qr_code: issued.qr_code().to_string(),
            payable,
            xml: issued.xml().to_string(),
        })
    }
}

async fn issue_invoice(
    State(issuer): State<Arc<Issuer>>,
    Json(sale): Json<Sale>,
) -> Result<Json<IssuedInvoice>, (StatusCode, String)> {
    // Signing and validating are CPU work, so keep them
    // off the async threads.
    tokio::task::spawn_blocking(move || issuer.issue(&sale))
        .await
        .map_err(|error| {
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .map(Json)
        .map_err(|error| {
            (StatusCode::UNPROCESSABLE_ENTITY, error.to_string())
        })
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
    let app = Router::new()
        .route("/invoices", post(issue_invoice))
        .with_state(issuer);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app).await?;
    Ok(())
}

```

Run it and create an invoice:

```sh
cargo run
```

```sh
curl -X POST localhost:3000/invoices -H 'content-type: application/json' \
  -d '{"invoice_id": "INV-1", "lines": [{"description": "Notebook", "quantity": "2", "unit_price": "50"}]}'
```

The response has the hash, the QR code, the total of 115 and the signed XML. Wrong data gets
status 422 and a message that names the field.

Validation is much faster in a release build, so use `cargo run --release` when you measure.

## Before production

- `ChainPosition` works out the next counter and previous hash, but it does not store or
  lock anything. Keep the last invoice's counter and hash in your database, and lock the
  device's row while you issue an invoice (`SELECT ... FOR UPDATE`). Save the new values and
  the invoice in the same transaction. The example keeps them in memory, so a restart would
  begin a second chain.
- Load the certificate and key from a secret store, not from the working folder.
- Send invoices to ZATCA from a background task, so a slow network does not slow down the
  sale. `ZatcaClient` is `async`, so it needs no `spawn_blocking`.

## Next

- [Report the invoice](https://docs.fatoority.com/rust/guides/api/)
- [Show the QR code](https://docs.fatoority.com/rust/guides/qr/)
- [Go live](https://docs.fatoority.com/rust/guides/go-live/)
