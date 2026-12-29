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

The root has `Timestamp`, `Decimal`, `DecimalError`, `Error`, `ErrorKind` and `Diagnostic`.

## Features

It is off by default.

| Feature | Adds |
| --- | --- |
| `uuid` | A conversion from `uuid::Uuid` to `InvoiceUuid` |

```toml
fatoora-core = { version = "{{ version }}", features = ["uuid"] }
```

## Types

- Amounts, quantities and rates are `Decimal`. There is no conversion from `f64`, because it
  cannot hold most amounts exactly. See [Numbers](numbers.md).
- A builder and a finalized invoice are taken by value when you build and sign.
- Many enums are `#[non_exhaustive]`, so a `match` on them needs a `_` arm.

## Dates and times

| Type | Meaning |
| --- | --- |
| `Timestamp` | An exact moment, such as the end of a certificate or the time to sign at |
| `invoice::IssueTimestamp` | The issue time as the invoice states it: a clock in Riyadh or in UTC, in whole seconds |

`Timestamp::now()` is the current time, and `"2026-03-01T00:30:00+03:00".parse()?` reads RFC 3339 with any
offset. As text, a `Timestamp` is in Riyadh time; `to_utc_string()` gives UTC. `.into()` makes an
`IssueTimestamp` in Riyadh time from it, or the `InvoiceDate` in Riyadh.

A date library is not needed. If your application has one, convert through `std::time::SystemTime`:

```rust
// chrono::DateTime or time::OffsetDateTime
let time = Timestamp::try_from(SystemTime::from(date_time))?;
// jiff::Timestamp
let time = Timestamp::try_from(SystemTime::try_from(date_time)?)?;
```

For the other direction, `SystemTime::from(time)` converts with `.into()`, or with `.try_into()?` for `jiff`. For a
date, use its text: `InvoiceDate::parse(date.to_string())?`.

`SystemTime` also calculates. This is true when a certificate ends within 30 days:

```rust
let in_30_days = SystemTime::now() + Duration::from_secs(30 * 24 * 60 * 60);
let renew = SystemTime::from(certificate.not_after()) < in_30_days;
```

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
it yourself, and decode the response. See
[Custom transport](stored-responses.md#http-failures-and-custom-transport).

## Targets

| Target | What is different |
| --- | --- |
| Android | HTTPS trusts the certificates inside the crate, not the ones on the device |
| `wasm32-unknown-unknown` | There is no HTTP client, so use prepared requests. There is no clock either, so set `evaluated_at` when you validate. For the same reason there is no `Timestamp::now()`, and you sign with `sign_at`, `sign_xml_at` or `begin_signing_at`. |
