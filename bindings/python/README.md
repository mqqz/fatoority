# fatoority: ZATCA Phase 2 SDK for Python

fatoority is an open-source Python library for Saudi e-invoicing (Fatoora). It builds, signs,
checks and submits ZATCA invoices, and it needs neither Java nor ZATCA's own SDK.

[Documentation](https://docs.fatoority.com/python/) · [Free ZATCA tools](https://fatoority.com/tools/) ·
[ZATCA errors explained](https://fatoority.com/errors/) · [Source](https://github.com/mqqz/fatoority) ·
[Changelog](https://github.com/mqqz/fatoority/blob/main/CHANGELOG.md)

- Standard and simplified invoices, credit notes, debit notes and prepayments, as UBL 2.1 XML
- VAT and totals, calculated with exact decimals
- Offline UBL 2.1 validation and ZATCA SDK 238-R3.4.8 business rules (257 assertion sites, 245 distinct rule IDs)
- Signatures, invoice hashes and QR codes, with the key in memory or in an HSM or KMS
- CSRs, and the compliance and production credentials (CSIDs) of a device
- Reporting and clearance, synchronous or `async`

> fatoority is an independent project. It is not affiliated with or endorsed by ZATCA
> (Zakat, Tax and Customs Authority).

## Installation

```sh
pip install fatoority
```

Then `import fatoora`. The package is typed and has no runtime dependencies. It supports
Python 3.10 to 3.14. Python 3.14 needs fatoority 0.9. There are wheels for CPython on these platforms:

| Platform | Architecture |
| --- | --- |
| Linux with glibc 2.28 or later | x86-64 |
| macOS | Apple silicon |
| Windows | x86-64 |

`pip install "fatoority[async]"` adds `AsyncZatcaClient`, which sends requests with `httpx`.

## Quick start

This program builds a simplified invoice, signs it and runs the strict check: the schema,
ZATCA's rules, the signature, the QR code, the certificate and the invoice's place in the chain.
Nothing is sent. You need fatoority 0.9 or later.

To try it without a ZATCA account, save
[`certificate.pem` and `private-key.pem`](https://github.com/mqqz/fatoority/tree/main/docs/assets/examples)
next to your program. They are public, so use them only for testing.

```python
from datetime import datetime, timezone
from pathlib import Path
from uuid import uuid4

from fatoora import (Address, ChainPosition, InvoiceBuilder, InvoiceSigner, InvoiceSubType,
                     InvoiceTypeKind, PaymentMeans, VatCategory)

# The device's first invoice. For the next one, use ChainPosition.after(counter, hash).
position = ChainPosition.first()

invoice = (
    InvoiceBuilder(
        InvoiceTypeKind.TAX, InvoiceSubType.SIMPLIFIED,
        id="INV-1001",
        uuid=uuid4(),
        issue_datetime=datetime.now(timezone.utc),
        currency="SAR",
        chain_position=position,
    )
    .set_seller(
        "Example Store",
        address=Address("SA", "Riyadh", "King Fahd Road", "1234", "12222",
                        additional_number="5678", district="Olaya"),
        vat_id="399999999900003", other_id="7003339333", other_id_scheme="CRN",
    )
    .add_payment_means(PaymentMeans("10"))  # 10 = cash
    .add_line_item(description="Notebook", quantity="2", unit_code="PCE", unit_price="50",
                   vat_rate="15", vat_category=VatCategory.STANDARD)
    .build()
)
print(invoice.totals.tax_amount, invoice.totals.payable_amount)  # 15 115

# Sign with the certificate and key of your device.
signer = InvoiceSigner.from_pem(Path("certificate.pem").read_text(),
                                Path("private-key.pem").read_text())
signed = invoice.sign(signer)

# The strict check raises IssuanceValidationError on failure. Warnings allow issuance.
validated = signed.validate_for_issuance(position)
for warning in validated.warnings:
    print(warning.code, warning.message)
Path("signed.xml").write_bytes(validated.invoice.xml.encode())
print(signed.invoice_hash, signed.qr_code)
```

## Submit to ZATCA

This reports a simplified invoice. For a standard invoice, call `clear_standard_invoice`, and give
the buyer the XML that ZATCA returns.

```python
import os
from fatoora import Config, Environment, ProductionCsid, SignedInvoice, ZatcaClient

environment = Environment.NON_PRODUCTION  # the sandbox; or SIMULATION, PRODUCTION
with ZatcaClient(Config(environment)) as client:
    with ProductionCsid(environment, token=os.environ["ZATCA_TOKEN"],
                        secret=os.environ["ZATCA_SECRET"]) as credentials:
        with SignedInvoice.from_file("signed.xml") as invoice:
            with client.report_simplified_invoice(
                invoice, credentials, accept_language="en"
            ) as response:
                response.ensure_accepted()  # HTTP success alone is not acceptance.
                print(response.outcome.name)  # ACCEPTED or DUPLICATE
```

## Onboard a device

Create the private key and the certificate request (CSR) once per device. Start from the sample
[`csr.properties`](https://github.com/mqqz/fatoority/blob/main/docs/assets/examples/csr.properties):

```python
from fatoora import CsrProperties, Environment, SigningKey

properties = CsrProperties.from_file("csr.properties")
key = SigningKey.generate()
csr = properties.build(key, Environment.NON_PRODUCTION)
csr_pem, key_pem = csr.to_pem(), key.to_pem()
```

Then send ZATCA the CSR and an OTP, the one-time password that you get in the Fatoora portal, with
`request_compliance_csid`. Send your sample invoices with `check_invoice_compliance`, and get the
final credentials with `request_production_csid`. [API requests](https://docs.fatoority.com/python/guides/api/) has the code.

## Guides

| Goal | Guide |
| --- | --- |
| Use it in a web application | [FastAPI and Django](https://docs.fatoority.com/python/guides/fastapi-django/) |
| Follow one invoice from start to sandbox | [Sandbox walkthrough](https://docs.fatoority.com/python/guides/sandbox-walkthrough/) |
| Build invoices, credit notes, discounts and mixed VAT | [Invoice creation](https://docs.fatoority.com/python/guides/invoice-creation/), [recipes](https://docs.fatoority.com/python/guides/invoice-recipes/) |
| Sign with a PEM key, or with an HSM or cloud KMS | [Signing](https://docs.fatoority.com/python/guides/invoice-signing/), [external signing](https://docs.fatoority.com/python/guides/external-signing/) |
| Check invoices before you send them | [Validation](https://docs.fatoority.com/python/guides/validation/), [what it proves](https://docs.fatoority.com/python/concepts/validation/) |
| Create a CSR, get credentials, report and clear | [CSR](https://docs.fatoority.com/python/guides/csr/), [API requests](https://docs.fatoority.com/python/guides/api/) |
| Move to production and renew credentials | [Go live](https://docs.fatoority.com/python/guides/go-live/) |
| Fix common errors | [Troubleshooting](https://docs.fatoority.com/python/guides/troubleshooting/) |
| Look something up | [Python reference](https://docs.fatoority.com/python/reference/package/) |

## Good to know

| Topic | What to know |
| --- | --- |
| Amounts | Input is `Decimal`, `str` or `int`, and output is `Decimal`. A `float` is an error. |
| Issue time | A `datetime` with a time zone, or text such as `"2026-10-26T12:00:00"` in Riyadh time. With a final `Z` it is UTC. |
| Objects | Keys, invoices, clients and responses hold memory outside Python. Close them with `with` or `close()`. Building uses up the builder, and signing uses up the invoice, even when they fail. |
| Errors | Each kind has a subclass of `FatooraError`, such as `InvalidInputError` or `NetworkError`, with `.code`, `.kind`, `.message` and `.details`. |
| Timeout | A request can take 60 seconds. Use `ZatcaClient(config, timeout=30)` for another limit. |
| Reports | `validate_zatca` returns a report and does not raise for a bad invoice. Without the previous invoice hash, the report is incomplete. |
| No clear result | A timeout or server error can leave submission status unknown. The client does not retry automatically. Retry the same operation with the exact signed XML, without rebuilding or signing again. |
| Local checks | The ZATCA validation profile skips signature and QR stages for standard invoices. Local checks cannot establish certificate trust or predict acceptance. |

## Free tools and error lookup

These tools run in your browser, and nothing you paste is uploaded:

- [ZATCA XML validator](https://fatoority.com/tools/xml-validator/): UBL schema and ZATCA business rule checks
- [ZATCA QR code decoder](https://fatoority.com/tools/qr-decoder/): the seller, VAT number, totals, hash and signature
- [Invoice hash calculator](https://fatoority.com/tools/invoice-hash/): compare the hash with the one in the XML
- [All tools](https://fatoority.com/tools/): also sample invoices, an XML viewer, and CSR and certificate inspectors

Did ZATCA return an error such as `invalid-invoice-hash` or `BR-KSA-27`? Look it up in
[ZATCA errors explained](https://fatoority.com/errors/).

## Upgrading

Version 0.9 has breaking changes. Read [Upgrade from 0.8 to 0.9](https://docs.fatoority.com/python/upgrading/0.9/) first. Older guides: [0.8](https://docs.fatoority.com/python/upgrading/0.8/), [0.7](https://docs.fatoority.com/python/upgrading/0.7/), [0.6](https://docs.fatoority.com/python/upgrading/0.6/).

## License

The original code is available under `MIT OR Apache-2.0`. The wheel also contains validation rules and
messages from ZATCA's SDK, which keep their own terms, including LGPL v3. It includes their full text.
Read [THIRD_PARTY_NOTICES.md](https://github.com/mqqz/fatoority/blob/main/THIRD_PARTY_NOTICES.md) before you distribute
it: the terms on source code and relinking can apply to you. No ZATCA SDK JAR is included.

To build from source, see
[DEVELOPMENT.md](https://github.com/mqqz/fatoority/blob/main/bindings/python/DEVELOPMENT.md).
