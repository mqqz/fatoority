# Create an invoice

Source: https://docs.fatoority.com/python/guides/invoice-creation/

You give the seller and the items. fatoority calculates the VAT and totals and
writes the XML. This example sells two notebooks at SAR 50 each.

You need [a project with the package installed](https://docs.fatoority.com/python/#set-up-a-project).

Save this file, or [download it](https://docs.fatoority.com/assets/examples/python/creation.py):

```python title="creation.py"
from datetime import datetime, timezone
from pathlib import Path
from uuid import UUID
from fatoora import (
    Address, ChainPosition, InvoiceBuilder, InvoiceSubType, InvoiceTypeKind,
    PaymentMeans, VatCategory,
)

seller_address = Address(
    "SA", "Riyadh", "King Fahd Road", "1234", "12222",
    additional_number="5678", district="Olaya",
)
invoice = (
    InvoiceBuilder(
        InvoiceTypeKind.TAX, InvoiceSubType.SIMPLIFIED,
        id="INV-1001",
        uuid=UUID("8e6000cf-1a98-4174-b3e7-b5d5954bc10d"),
        issue_datetime=datetime(2026, 10, 26, 9, 0, tzinfo=timezone.utc),
        currency="SAR",
        # The device's first invoice. For the next one, use
        # ChainPosition.after(counter, hash).
        chain_position=ChainPosition.first(),
    )
    .set_seller(
        "Example Store", address=seller_address, vat_id="399999999900003",
        other_id="7003339333", other_id_scheme="CRN",
    )
    .add_payment_means(PaymentMeans("10"))
    .add_line_item(
        description="Notebook", quantity="2", unit_code="PCE",
        unit_price="50", vat_rate="15", vat_category=VatCategory.STANDARD,
    )
    .build()
)
Path("invoice.xml").write_text(invoice.xml, encoding="utf-8")
totals = invoice.totals
print(f"VAT: {totals.tax_amount} SAR")
print(f"Payable: {totals.payable_amount} SAR")
print("Saved invoice.xml")

```

Run it:

```sh
python creation.py
```

You should see:

```text
VAT: 15 SAR
Payable: 115 SAR
Saved invoice.xml
```

## What you provide

- An ID of your own, such as `INV-1001`, and a new random UUID for each invoice.
- The issue time. Between midnight and 03:00 in Riyadh, the date in UTC is the day
  before; see [time of issue](https://docs.fatoority.com/python/reference/invoice-model/#issue-time).
- Its place in the chain: its counter, and the hash of the
  [invoice before it](https://docs.fatoority.com/python/concepts/e-invoicing/#invoices-form-a-chain). This one is the first of its
  device. For the next one, see [chain position](https://docs.fatoority.com/python/reference/invoice-model/#chain-position).
- The seller, with a VAT number and address. A standard (B2B) invoice also needs the buyer.
- At least one item, with its price before VAT.

Pass amounts as strings, integers or `Decimal`. A `float` is rejected.

## Next

- [Add discounts, other VAT rates and credit notes](https://docs.fatoority.com/python/guides/invoice-recipes/)
- [Sign the invoice](https://docs.fatoority.com/python/guides/invoice-signing/)
- [Every field you can set](https://docs.fatoority.com/python/reference/invoice-model/)
