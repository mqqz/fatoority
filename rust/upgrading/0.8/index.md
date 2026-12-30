# Upgrade from 0.7 to 0.8

Source: https://docs.fatoority.com/rust/upgrading/0.8/

```toml
[dependencies]
fatoora-core = "0.8.0"
```

0.8 can sign with a key in [an HSM or a cloud key service](https://docs.fatoority.com/rust/guides/external-signing/).
Five changes can affect your code.

## The signer returns a certificate

The signer now gives you a `Certificate`, which you can save as before. You can also read its
dates, VAT number and invoice types.

```rust
// 0.7
let pem = signer.certificate_pem()?;
let der = signer.certificate_der()?;
// 0.8: cannot fail
let pem = signer.certificate().to_pem();
let der = signer.certificate().to_der();
```

## A wrong key fails earlier

A private key that does not belong to the certificate is now an error when you create the
signer. In 0.7 it was an error when you signed the first invoice.

## An expired certificate cannot sign

Signing now fails when the certificate has expired or is not valid yet. ZATCA rejects such
invoices anyway. The check uses today's date, not the date of the invoice.

If your tests sign with an expired certificate, they need a new one.

## A duplicate is no longer an error

When you send an invoice again, ZATCA answers with HTTP 409 for reporting and HTTP 208 for
clearance. In 0.7, the 409 was an error. Now both give you a response with the outcome
`InvoiceOutcome::Duplicate`, and `ensure_accepted` passes.

If you caught that error, check the outcome instead.
See [Sending an invoice again](https://docs.fatoority.com/rust/reference/send-again/).

A failed connection or a timeout is now `ZatcaError::NetworkError` instead of
`ZatcaError::Http`. The kind is still `ErrorKind::Network`. `Http` is only for a client that
could not be created or a malformed request.

When you request credentials, HTTP 429 is now an API error instead of a parse error, and you can
try again after it and after HTTP 5xx.

## CSR properties have names

`CsrProperties::new` takes a `CsrFields` instead of nine strings, so you cannot swap two of
them by mistake:

```rust
use fatoora_core::csr::{CsrFields, CsrProperties};

let properties = CsrProperties::new(CsrFields {
    common_name: "TST-886431145-399999999900003".into(),
    serial_number: "1-TST|2-TST|3-ed22f1d8-e6a2-1118-9b58-d9a8f11e445f".into(),
    organization_identifier: "399999999900003".into(),
    organization_unit_name: "Riyadh Branch".into(),
    organization_name: "Maximum Speed Tech Supply LTD".into(),
    country_name: "SA".into(),
    invoice_type: "1100".into(),
    location_address: "RRRD2929".into(),
    industry_business_category: "Supply activities".into(),
})?;
```

`CsrError::Validation` now has a `field` next to its `message`. The `fatoora-derive` crate is
gone, so remove it if you depended on it.

## New

- [Sign with an HSM or a cloud key service](https://docs.fatoority.com/rust/guides/external-signing/), for invoices and for
  the CSR.
- Read a certificate from PEM or DER, with its subject, issuer, serial number, dates, VAT number
  and invoice types.
- Create a signer from a certificate and a key.
- See if you can send the same invoice again after an error:
`ZatcaError::is_transient()`.
