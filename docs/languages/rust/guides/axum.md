---
title: ZATCA E-Invoicing in Rust with Axum
description: Issue signed ZATCA Phase 2 invoices from an Axum endpoint in Rust, with one shared signer, a safe invoice chain and no blocked async threads.
---

# Axum

Issue a signed invoice from a web request. One shared value holds the signer, so the
certificate and key load once. The `Issuer` in this example has no Axum in it, so it works
the same in Actix Web or Rocket.

## Create the project

```sh
cargo new zatca-web && cd zatca-web
cargo add fatoora-core --features chrono,uuid
cargo add axum chrono
cargo add uuid --features v4
cargo add serde --features derive
cargo add tokio --features macros,net,rt-multi-thread
```

Then download a practice certificate and key. They are public, so use them only for testing:

{{ files("certificate.pem", "private-key.pem") }}

## Add the service

Save this as `src/main.rs` ([download](/assets/examples/sdk/rust/axum.rs)):

```rust
--8<-- "docs/assets/examples/sdk/rust/axum.rs"
```

Run it and create an invoice:

```sh
cargo run
```

```sh
curl -X POST localhost:3000/invoices -H 'content-type: application/json' \
  -d '{"invoice_id": "INV-1", "lines": [{"description": "Notebook", "quantity": "2", "unit_price": "50"}]}'
```

The answer has the hash, the QR code, the total of 115 and the signed XML. Wrong data gets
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

- [Report the invoice](api.md)
- [Show the QR code](qr.md)
- [Go live](go-live.md)
