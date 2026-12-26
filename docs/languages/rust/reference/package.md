---
title: Rust Crate Reference
description: How the fatoora-core crate works. Modules, features, async requests, supported targets, WebAssembly, and Android.
---

# Rust crate

The crate is `fatoora-core`. The full API is on [docs.rs](https://docs.rs/fatoora-core).

```toml
[dependencies]
fatoora-core = "{{ version }}"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

You only need Tokio for API requests. The crate needs Rust 1.92 or later.

## Modules

| Module | Contents |
| --- | --- |
| `invoice` | Building, reading and signing invoices |
| `invoice::validation` | The schema check and the ZATCA check |
| `invoice::xml` | Reading and writing XML |
| `invoice::sign` | Signers and signatures |
| `csr` | CSRs and private keys |
| `certificate` | Certificates and public keys |
| `api` | The ZATCA client, credentials and responses |
| `config` | The ZATCA environment |

The root has `Decimal`, `DecimalError`, `Error`, `ErrorKind` and `Diagnostic`.

## Features

Both are off by default.

| Feature | Adds |
| --- | --- |
| `chrono` | Conversions from `chrono` dates and times to invoice types |
| `uuid` | A conversion from `uuid::Uuid` to `InvoiceUuid` |

```toml
fatoora-core = { version = "{{ version }}", features = ["chrono", "uuid"] }
```

## Types

- Amounts, quantities and rates are `Decimal`. There is no conversion from `f64`, because it
  cannot hold most amounts exactly. See [Numbers](numbers.md).
- A builder and a finalized invoice are taken by value when you build and sign.
- Many enums are `#[non_exhaustive]`, so a `match` on them needs a `_` arm.

## Sharing between threads

Signers, keys, invoices, credentials and the client are `Send` and `Sync`. Create one
`InvoiceSigner` when the application starts and share it in an `Arc`. Signing only borrows it, so
several threads can sign at the same time. See [Axum](../guides/axum.md) for a complete server.

Building takes the builder and signing takes the invoice, also when they fail. Clone what you
want to try again with.

## API requests

`ZatcaClient` is async and uses `reqwest`, so call it on a Tokio runtime. Building, signing and
validation are ordinary functions. Validation can take long enough to hold up other tasks, so run
it with `tokio::task::spawn_blocking` in a server.

To use another HTTP client, prepare the request with a method that starts with `prepare_`, send
it yourself, and decode the answer. See
[Custom transport](api-client.md#http-failures-and-custom-transport).

## Targets

| Target | What is different |
| --- | --- |
| Android | HTTPS trusts the certificates inside the crate, not the ones on the device |
| `wasm32-unknown-unknown` | There is no HTTP client, so use prepared requests. There is no clock either, so set `evaluated_at` when you validate. Signing is not supported, because it has to check the dates of the certificate. |
