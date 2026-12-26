# Fatoority: ZATCA Phase 2 SDK for Python

Open-source Python library for Saudi Arabian e-invoicing (Fatoora). Generate,
sign, validate and submit ZATCA invoices without installing Java or the official SDK.

- Standard and simplified tax invoices, credit notes, debit notes and prepayments
- UBL 2.1 XML generation with exact decimal VAT and totals
- Offline XSD and business-rule validation (all 257 rules of ZATCA SDK 238-R3.4.8)
- ECDSA signing, invoice hashes and QR code generation, with the key in memory or in an HSM or KMS
- CSR generation and device onboarding (compliance and production CSIDs)
- Clearance and reporting APIs, synchronous or `async`

The native core is written in Rust and ships inside the wheel. Typed, with no
runtime dependencies. [Documentation](https://docs.fatoority.com/python/) ·
[Source](https://github.com/mqqz/fatoority) ·
[Changelog](https://github.com/mqqz/fatoority/blob/main/CHANGELOG.md)

> Fatoority is not affiliated with or endorsed by ZATCA (Zakat, Tax and Customs Authority).

## Installation

```sh
pip install fatoority
```

The import name is `fatoora`. Wheels are published for CPython 3.10 to 3.14 on
Linux x86-64 (glibc 2.28+), macOS on Apple Silicon and Windows x64; nothing else
needs to be installed. CPython 3.14 needs a version newer than 0.8.0.

## Quick start

Build a simplified invoice, sign it and check it against ZATCA's rules, all
offline. To try it without onboarding, use the demonstration
[`certificate.pem` and `private-key.pem`](https://github.com/mqqz/fatoority/tree/main/docs/assets/examples).

```python
from datetime import datetime, timezone
from pathlib import Path
from uuid import uuid4

from fatoora import (Address, InvoiceBuilder, InvoiceSigner, InvoiceSubType,
                     InvoiceTypeKind, PaymentMeans, VatCategory, validate_zatca)

# Hash of the previous invoice; this is the fixed value for a device's first one.
previous_hash = "NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ=="

invoice = (
    InvoiceBuilder(
        InvoiceTypeKind.TAX, InvoiceSubType.SIMPLIFIED,
        id="INV-1001",
        uuid=uuid4(),
        issue_datetime=datetime.now(timezone.utc),
        currency="SAR",
        previous_invoice_hash=previous_hash,
        invoice_counter=1,
        vat_category=VatCategory.STANDARD,
    )
    .set_seller(
        "Example Store",
        address=Address("SA", "Riyadh", "King Fahd Road", "1234", "12222",
                        additional_number="5678", district="Olaya"),
        vat_id="399999999900003", other_id="7003339333", other_id_scheme="CRN",
    )
    .add_payment_means(PaymentMeans("10"))
    .add_line_item(description="Notebook", quantity="2", unit_code="PCE", unit_price="50",
                   vat_rate="15", vat_category=VatCategory.STANDARD)
    .build()
)
print(invoice.totals.tax_amount, invoice.totals.payable_amount)  # 15 115

# Sign with the certificate and key issued during onboarding.
signer = InvoiceSigner.from_pem(Path("certificate.pem").read_text(),
                                Path("private-key.pem").read_text())
signed = invoice.sign(signer)
Path("signed.xml").write_text(signed.xml, encoding="utf-8")
print(signed.embedded_invoice_hash, signed.qr_code)

# Run ZATCA's XSD and business rules locally before submitting.
report = validate_zatca(signed.xml, previous_invoice_hash=previous_hash)
for finding in report.findings:
    print(finding.severity.value, finding.code, finding.message)
print("valid:", report.is_valid)
```

## Submit to ZATCA

Report a simplified invoice (or clear a standard one with
`clear_standard_invoice`) using the credentials from onboarding:

```python
import os
from fatoora import ClearanceMode, Config, Environment, ProductionCsid, SignedInvoice, ZatcaClient

environment = Environment.NON_PRODUCTION  # or SIMULATION, PRODUCTION
with Config(environment) as config, ZatcaClient(config) as client:
    with ProductionCsid(environment, token=os.environ["ZATCA_TOKEN"],
                        secret=os.environ["ZATCA_SECRET"]) as credentials:
        with SignedInvoice.from_file("signed.xml") as invoice:
            with client.report_simplified_invoice(
                invoice, credentials, clearance=ClearanceMode.DISABLED, accept_language="en"
            ) as response:
                response.ensure_accepted()
                print(response.reporting_status)
```

`pip install "fatoority[async]"` adds `AsyncZatcaClient`, which sends through `httpx`.

## Onboard a device

Generate the signing key and the certificate signing request that ZATCA exchanges
for a compliance CSID:

```python
from fatoora import CsrProperties, Environment, SigningKey

properties = CsrProperties.from_file("csr.properties")
key = SigningKey.generate()
csr = properties.build(key, Environment.NON_PRODUCTION)
csr_pem, key_pem = csr.to_pem(), key.to_pem()
```

## Guides

| Task | Guide |
| --- | --- |
| Step-by-step integration with FastAPI and Django, common errors | [Integration guide](https://docs.fatoority.com/python/) |
| End-to-end sandbox run: create, sign, validate, report | [Sandbox walkthrough](https://docs.fatoority.com/python/guides/sandbox-walkthrough/) |
| Build invoices, credit notes, discounts, mixed VAT | [Invoice creation](https://docs.fatoority.com/python/guides/invoice-creation/), [recipes](https://docs.fatoority.com/python/guides/invoice-recipes/) |
| Sign with a PEM key, or an HSM or cloud KMS | [Signing](https://docs.fatoority.com/python/guides/invoice-signing/), [external signing](https://docs.fatoority.com/python/guides/external-signing/) |
| Read validation reports | [Validation](https://docs.fatoority.com/python/guides/validation/) |
| CSR, CSIDs, reporting and clearance | [CSR](https://docs.fatoority.com/python/guides/csr/), [API requests](https://docs.fatoority.com/python/guides/api/) |
| Full Python API | [Python reference](https://docs.fatoority.com/python/reference/package/) |

## Good to know

- **Types.** Timestamps accept a timezone-aware `datetime` or `YYYY-MM-DDTHH:MM:SSZ`
  text; UUIDs accept `uuid.UUID` or text. Amounts are exact decimals, never floats.
  Invoice data is read through properties (`invoice.seller.address.city`) and
  returned as frozen dataclasses that can be passed back to a builder.
- **Errors.** Failures raise a `FatooraError` subclass per kind, such as
  `InvalidInputError`, `ValidationError` or `NetworkError`, each with `.code`,
  `.kind`, `.message` and structured `.details`.
- **Validation.** `validate_zatca` returns a frozen `ZatcaReport` (`report.to_json()`
  gives JSON). It keeps warnings and distinguishes rejection from incomplete
  coverage: without the previous invoice hash the report is incomplete. Standard
  invoices skip signature and QR checks in this SDK profile. Passing locally does
  not establish certificate issuer trust or acceptance by the ZATCA gateway.
- **Resources.** Native objects are context managers; use `with` to release keys
  and large invoices promptly.

## Upgrading

See the migration guides for [0.9](https://docs.fatoority.com/python/upgrading/0.9/),
[0.8](https://docs.fatoority.com/python/upgrading/0.8/),
[0.7](https://docs.fatoority.com/python/upgrading/0.7/) and
[0.6](https://docs.fatoority.com/python/upgrading/0.6/).

## License

Original project code is `MIT OR Apache-2.0`. The wheel also contains validation
rules derived from ZATCA's SDK under their own terms; see `THIRD_PARTY_NOTICES.md`
in the package or the
[repository](https://github.com/mqqz/fatoority/blob/main/THIRD_PARTY_NOTICES.md).
No ZATCA SDK JAR is bundled.

Building from source and running the tests is covered in
[DEVELOPMENT.md](https://github.com/mqqz/fatoority/blob/main/bindings/python/DEVELOPMENT.md).
