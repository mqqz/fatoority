# ZATCA Phase 2 Python SDK

Source: https://docs.fatoority.com/python/

Create, sign and validate a Saudi e-invoice (ZATCA Phase 2, Fatoora) in a few
minutes. This runs on your computer. You need no ZATCA account and no internet
connection after the install.

## Set up a project

You need Python 3.10 to 3.14. Python 3.14 needs fatoority 0.9.

```sh
python -m venv .venv
source .venv/bin/activate        # Windows: .venv\Scripts\activate
pip install fatoority
```

The package is `fatoority`; you import it as `fatoora`.

Then download a practice certificate and key. They are public, so use them only
for testing:

```sh
curl -O https://docs.fatoority.com/assets/examples/certificate.pem
curl -O https://docs.fatoority.com/assets/examples/private-key.pem
```

## Your first invoice

This sells two notebooks at SAR 50 each, plus 15% VAT.

Save this file, or [download it](https://docs.fatoority.com/assets/examples/sdk/python/quickstart.py):

```python title="quickstart.py"
"""Build, sign and validate a ZATCA Phase 2 simplified invoice, offline."""
from datetime import datetime, timezone
from pathlib import Path
from uuid import uuid4

from fatoora import (
    Address, ChainPosition, FatooraError, InvoiceBuilder, InvoiceSigner,
    InvoiceSubType, InvoiceTypeKind, IssuanceValidationError, PaymentMeans,
    VatCategory,
)

def main() -> None:
    # The place of this invoice in the chain of the device. After the first
    # one, store the counter and hash of each invoice, and use
    # ChainPosition.after(counter, hash).
    position = ChainPosition.first()

    # 1. Build the invoice. Totals and VAT are calculated for you.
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
            vat_id="399999999900003",
            other_id="7003339333", other_id_scheme="CRN",
        )
        .add_payment_means(PaymentMeans("10"))  # 10 = cash
        .add_line_item(
            description="Notebook", quantity="2", unit_code="PCE",
            unit_price="50", vat_rate="15",
            vat_category=VatCategory.STANDARD,
        )
        .build()
    )
    totals = invoice.totals
    print(f"Net: {totals.line_extension} SAR, VAT: {totals.tax_amount} SAR, "
          f"payable: {totals.payable_amount} SAR")

    # 2. Sign it. This adds the cryptographic stamp, the
    # invoice hash and the QR code.
    signer = InvoiceSigner.from_pem(Path("certificate.pem").read_text(),
                                    Path("private-key.pem").read_text())
    signed = invoice.sign(signer)
    print("Invoice hash:", signed.invoice_hash)
    print("QR payload:", signed.qr_code[:32] + "...")

    # 3. Validate locally: UBL schema, ZATCA business rules, signature, QR,
    # hash chain and certificate.
    try:
        validated = signed.validate_for_issuance(position)
    except IssuanceValidationError as error:
        for finding in error.findings:
            severity = finding.severity.value
            print(f"{severity}: {finding.code} {finding.message}")
        raise SystemExit("Local ZATCA validation failed; nothing was saved")
    for warning in validated.warnings:
        print(f"Warning: {warning.code} {warning.message}")
    print("Local ZATCA validation: passed")

    Path("signed.xml").write_bytes(validated.invoice.xml.encode())
    print("Saved signed.xml")

if __name__ == "__main__":
    try:
        main()
    except FatooraError as error:
        name = type(error).__name__
        raise SystemExit(f"{name} (code {error.code}): {error.message}")

```

Run it:

```sh
python quickstart.py
```

You should see:

```text
Net: 100 SAR, VAT: 15 SAR, payable: 115 SAR
Invoice hash: 2F8o6QJsKIIA4rfVz8negGoDCr5FYgZh6A1rUAxIl5o=
QR payload: AQ1FeGFtcGxlIFN0b3JlAg8zOTk5OTk5...
Local ZATCA validation: passed
Saved signed.xml
```

`signed.xml` is a complete Phase 2 invoice, with its signature, hash and QR code.
Your hash will be different, because every invoice has its own ID and time.

## What happened

1. You gave the seller and the items, and fatoority calculated the VAT and wrote the XML.
2. Signing added the signature, the hash and the QR code.
3. The strict check ran all of ZATCA's business rules on your computer. It also compared the
   invoice with the certificate and with its place in the chain.

Nothing was sent to ZATCA. [How e-invoicing works](https://docs.fatoority.com/python/concepts/e-invoicing/) explains the
signature, the chain and the two kinds of invoice in five minutes.

## Add it to your application

There are complete examples for [FastAPI and Django](https://docs.fatoority.com/python/guides/fastapi-django/). In any
other framework the code is the same.

Wherever it runs, four things matter:

- Load the certificate and key once, when the application starts, and reuse the signer.
- Keep the counter and the last hash in your database, because every invoice contains the hash
  of the one before it. Lock the device while you issue an invoice, and save everything in one
  transaction.
- Store the signed XML exactly as you got it. Even formatting it breaks the signature.
- ZATCA must clear a standard (B2B) invoice before you give it to the buyer. You can hand over a
  simplified (B2C) invoice right away, and report it within 24 hours.

## Common errors

| You see | Do this |
| --- | --- |
| `No module named 'fatoority'` | `import fatoora`. The package and the import have different names. |
| `No matching distribution found for fatoority` | Use Python 3.10 to 3.14 on Linux x86-64, Windows x64 or an Apple Silicon Mac. Python 3.14 needs fatoority 0.9. Alpine, Linux on arm64 and Intel Macs have no package. In Docker on a Mac, add `--platform linux/amd64`. |

[Fix common errors](https://docs.fatoority.com/python/guides/troubleshooting/) has the errors from building, validating and
sending. For a ZATCA code such as `BR-KSA-98`, see
[ZATCA errors explained](https://fatoority.com/errors/).

## Questions

**Do I need Java or ZATCA's own SDK?** No. The rules and schemas are built in.

**Does it work offline?** Yes. Only getting credentials and sending invoices use the network.

**If it passes here, will ZATCA accept it?** Usually. The library checks the schema and all 257
business rules of ZATCA's SDK, but ZATCA has the final word. See
[what local validation proves](https://docs.fatoority.com/python/concepts/validation/).

**Which invoices can it create?** Standard (B2B) and simplified (B2C) tax invoices, credit notes,
debit notes and prepayments.

**Does it run in Docker?** Yes, on a Debian or Ubuntu image for x86-64, such as
`python:3.13-slim`. Alpine is not supported.

**Does it work with `asyncio`?** Yes. `AsyncZatcaClient` sends the requests. See
[the asynchronous client](https://docs.fatoority.com/python/reference/package/#asynchronous-client).

**What does it cost?** Nothing. It is open source under the MIT or Apache 2.0 license. The ZATCA
rules inside it [keep their own terms](https://docs.fatoority.com/python/reference/xml-and-schemas/#licenses).

## Next

- [Send your first sandbox invoice](https://docs.fatoority.com/python/guides/sandbox-walkthrough/)  
  One complete program that you run offline, then against ZATCA's test system.
- [Discounts, VAT and credit notes](https://docs.fatoority.com/python/guides/invoice-recipes/)  
  Short recipes, with prepayments and other VAT rates.
- [Validate an invoice](https://docs.fatoority.com/python/guides/validation/)  
  Check your own invoices, or those of another system.
- [Read the QR code](https://docs.fatoority.com/python/guides/qr/)  
  Get its text and draw it on a receipt.
- [Create a CSR and private key](https://docs.fatoority.com/python/guides/csr/)  
  The first step to register a device with ZATCA.
- [Report and clear invoices](https://docs.fatoority.com/python/guides/api/)  
  Get credentials, send invoices and read the result.
- [Sign with an HSM or KMS](https://docs.fatoority.com/python/guides/external-signing/)  
  Keep the private key out of your application.
- [Go live](https://docs.fatoority.com/python/guides/go-live/)  
  Move from the sandbox to production.
