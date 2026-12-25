---
title: ZATCA Phase 2 Python SDK - Complete Integration Guide
description: Integrate ZATCA Phase 2 e-invoicing in Python, Django or FastAPI. Install with pip, then build, sign, validate and report Saudi invoices.
---

# ZATCA Phase 2 Python SDK: complete integration guide

`fatoority` is an open-source Python SDK for ZATCA Phase 2 (Fatoora) e-invoicing in
Saudi Arabia. It builds the UBL XML, calculates VAT, signs the invoice, generates
the QR code, validates against ZATCA's rules and calls the reporting and clearance
APIs. It installs with `pip` as a self-contained wheel.

This guide goes from an empty folder to a signed, validated invoice, then shows
FastAPI and Django integration and what changes for production.

## What you need

- CPython 3.10, 3.11, 3.12 or 3.13. Version 0.8.0 has no CPython 3.14 wheels; the
  next release adds them.
- Linux x86-64 (glibc 2.28 or later), macOS on Apple Silicon, or Windows x64
- No ZATCA account for the first example: it runs offline with a demonstration certificate

## Install the Python SDK

```sh
python -m venv .venv
source .venv/bin/activate        # Windows: .venv\Scripts\activate
pip install fatoority
```

The package is named `fatoority` on PyPI and imported as `fatoora`.

Download the demonstration certificate and key into your working folder. They are
public test files, not credentials for a real business:

```sh
curl -O https://docs.fatoority.com/assets/examples/certificate.pem
curl -O https://docs.fatoority.com/assets/examples/private-key.pem
```

## Complete example: sign and validate a ZATCA invoice in Python

Save this as `quickstart.py`
([download](../assets/examples/sdk/python/quickstart.py)). It builds a simplified
tax invoice for two notebooks at SAR 50 with 15% VAT, signs it and runs the local
ZATCA checks.

```python
--8<-- "docs/assets/examples/sdk/python/quickstart.py"
```

Run it:

```sh
python quickstart.py
```

### Expected output

```text
Net: 100 SAR, VAT: 15 SAR, payable: 115 SAR
Invoice hash: 2F8o6QJsKIIA4rfVz8negGoDCr5FYgZh6A1rUAxIl5o=
QR payload: AQ1FeGFtcGxlIFN0b3JlAg8zOTk5OTk5...
Local ZATCA validation: passed
Saved signed.xml
```

Your invoice hash differs on every run because the UUID and issue time change.
`signed.xml` is a complete Phase 2 invoice: UBL 2.1 XML with the XAdES signature,
the invoice hash and the QR code embedded.

## What the code does

| Step | Call | Result |
| --- | --- | --- |
| Build | `InvoiceBuilder(...).build()` | UBL XML with totals and VAT calculated from exact decimals |
| Sign | `invoice.sign(signer)` | ECDSA signature, invoice hash and QR code added to the XML |
| Validate | `validate_zatca(xml, previous_invoice_hash=...)` | UBL schema, all 257 ZATCA business rules, signature, QR and hash-chain checks |

Amounts are `str`, `int` or `decimal.Decimal`, never `float`. Timestamps are
timezone-aware `datetime` values. For credit notes, discounts, mixed VAT rates and
standard (B2B) invoices with a buyer, see the
[invoice recipes](../guides/invoice-recipes.md).

## Use it in FastAPI

Load the signer once at startup and issue invoices from an endpoint
([download](../assets/examples/sdk/python/fastapi_app.py)):

```python
--8<-- "docs/assets/examples/sdk/python/fastapi_app.py"
```

```sh
pip install fastapi uvicorn
uvicorn fastapi_app:app
curl -X POST localhost:8000/invoices -H 'content-type: application/json' \
  -d '{"invoice_id": "INV-1", "lines": [{"description": "Notebook", "quantity": "2", "unit_price": "50"}]}'
```

Building, signing and validating are CPU work, so the endpoint is a plain `def`:
FastAPI runs it in its thread pool and the event loop stays free. For the network
call to ZATCA from `async` code, use `AsyncZatcaClient` (below).

## Use it in Django

The same calls work in a view, a service function or a Celery task. Keep the
invoice counter and previous hash on a model and lock the row, so two requests
cannot issue the same counter:

```python
from django.db import transaction
from fatoora import validate_zatca

from .models import Device, IssuedInvoice
from .zatca import build_invoice, signer   # InvoiceBuilder code as in quickstart.py


def issue_invoice(device_id, sale):
    with transaction.atomic():
        device = Device.objects.select_for_update().get(pk=device_id)
        invoice = build_invoice(sale, counter=device.invoice_counter + 1,
                                previous_hash=device.previous_invoice_hash)
        signed = invoice.sign(signer)
        report = validate_zatca(signed.xml, previous_invoice_hash=device.previous_invoice_hash)
        if not report.is_valid:
            raise ValueError([f"{f.code}: {f.message}" for f in report.errors])
        device.invoice_counter += 1
        device.previous_invoice_hash = signed.invoice_hash
        device.save()
        return IssuedInvoice.objects.create(
            device=device, uuid=signed.uuid, invoice_hash=signed.invoice_hash,
            qr_code=signed.qr_code, xml=signed.xml,
        )
```

Create the `InvoiceSigner` once per process, for example at module import, and
read the certificate and key from your secret store instead of the repository.

## Report the invoice to ZATCA

Simplified (B2C) invoices are reported within 24 hours of issue. Standard (B2B)
invoices are cleared before you hand them to the buyer. Both need the credentials
you receive during onboarding:

```python
--8<-- "docs/assets/examples/python/api.py"
```

In `asyncio` code, install `pip install "fatoority[async]"` and use the same
methods on `AsyncZatcaClient`, which sends through `httpx`:

```python
--8<-- "docs/assets/examples/python/api_async.py"
```

A 2xx response is not acceptance: call `response.ensure_accepted()` or read
`response.outcome`. For clearance, use `clear_standard_invoice` and keep
`response.cleared_invoice_xml`. See the [API guide](../guides/api.md).

## Go live

1. **Onboard each device.** Generate a key and CSR with `CsrProperties` and
   `SigningKey` ([CSR guide](../guides/csr.md)), get an OTP from the Fatoora portal,
   then exchange the CSR for a compliance CSID, pass the compliance checks and
   request a production CSID ([API guide](../guides/api.md#obtain-credentials)).
2. **Keep the chain.** Each device has its own invoice counter and previous
   invoice hash. Store both with the invoice, in one transaction.
3. **Protect the key.** Load it from a secret manager, or keep it in an HSM or
   cloud KMS with [external signing](../guides/external-signing.md).
4. **Switch environment.** Use `Environment.SIMULATION` for end-to-end tests and
   `Environment.PRODUCTION` to go live. Credentials belong to one environment.

The [sandbox walkthrough](../guides/sandbox-walkthrough.md) is a runnable Python
program that does all of this against ZATCA's Integration Sandbox.

## Common errors and fixes

| Error | Cause | Fix |
| --- | --- | --- |
| `ModuleNotFoundError: No module named 'fatoority'` | The import name differs from the package name | `import fatoora` |
| `ERROR: No matching distribution found for fatoority` | No wheel for this Python or platform: Python 3.9 or older, Python 3.14 with version 0.8.0, Alpine/musl, Linux on arm64 (including Docker on Apple Silicon), or an Intel Mac | Use CPython 3.10 to 3.13 on a supported platform, for example `docker run --platform linux/amd64 python:3.13-slim` |
| `ValueError: issue_datetime must be timezone-aware` | A naive `datetime` | `datetime.now(timezone.utc)` |
| `TypeError: decimal values must be Decimal, str, or int` | A `float` amount such as `2.5` | Pass `"2.5"` or `Decimal("2.5")` |
| `ValidationError: invoice validation failed; Seller: Missing` | A required field was not set before `build()` | Read `error.details["issues"]` for each field and set it |
| `InvalidInputError: invoice has been consumed` | The unsigned invoice was used after `invoice.sign(signer)` | Read from the signed invoice (`signed.xml`, `signed.totals`), or read what you need before signing |
| `InvalidInputError: invalid signing input: private key does not match signing certificate` | The key is not the one the certificate was issued for, often from a later CSR attempt | Use the key generated with the CSR that produced this certificate |
| `InvalidInputError: ... expected a CERTIFICATE PEM block, got PRIVATE KEY` | Certificate and key arguments are swapped | `InvoiceSigner.from_pem(certificate, key)` |
| `report.is_valid` is `False` with no error findings | No `previous_invoice_hash` was passed, so the hash-chain stage could not run | Pass the previous invoice's hash |
| Finding `PIH_MISMATCH` | The hash in the invoice is not the one you passed to validation | Use the same stored hash for building and validating |
| Finding `SIGNATURE_DIGEST` | The XML changed after signing, often by pretty-printing or re-encoding | Store and send `signed.xml` byte for byte |
| Warning `BR-KSA-98` | The issue time is more than 24 hours old | A warning only; report simplified invoices within 24 hours |
| `UnauthorizedError` | Token, secret and environment do not belong together | Use credentials issued for the client's environment |
| `ApiError` from `ensure_accepted()` | ZATCA answered but did not accept the invoice | Read `response.validation_results` and fix the invoice before resending |

Every SDK error is a `FatooraError` subclass with a stable `.code`, a `.kind` and
structured `.details`. See [errors](../reference/errors.md).

## FAQ

**Do I need Java or the official ZATCA SDK?** No. The wheel contains a native
library written in Rust with the schemas and rules embedded.

**Does it work offline?** Building, signing, QR generation and validation need no
network. Only onboarding, reporting and clearance call ZATCA.

**Does passing local validation mean ZATCA will accept the invoice?** Not always.
The local checks cover the schema and all 257 business rules of ZATCA SDK
238-R3.4.8 and are [tested against the official SDK](../development/sdk-parity.md),
but the gateway also checks your certificate's issuer and has the final word.

## Next steps

- [Python package reference](../reference/bindings/python.md): every type, method and error
- [Invoice recipes](../guides/invoice-recipes.md): discounts, mixed VAT, credit notes, prepayments
- [Validation guide](../guides/validation.md): reading reports and incomplete results
- Other languages: [Node.js](nodejs.md), [C#](csharp.md), [Android](android.md), [Flutter](flutter.md)

fatoority is MIT or Apache-2.0 licensed and is not affiliated with ZATCA.
