"""The signer, and how a sale becomes an invoice."""
from datetime import datetime, timezone
from pathlib import Path
from uuid import uuid4

from django.conf import settings
from fatoora import (
    Address, InvoiceBuilder, InvoiceSigner, InvoiceSubType, InvoiceTypeKind,
    PaymentMeans, VatCategory,
)

# Django imports this module once per process, so the key loads once.
signer = InvoiceSigner.from_pem(
    Path(settings.ZATCA_CERT_PATH).read_text(),
    Path(settings.ZATCA_KEY_PATH).read_text(),
)
seller_address = Address(
    "SA", "Riyadh", "King Fahd Road", "1234", "12222",
    additional_number="5678", district="Olaya",
)


def build_invoice(invoice_id, lines, chain_position):
    builder = InvoiceBuilder(
        InvoiceTypeKind.TAX, InvoiceSubType.SIMPLIFIED,
        id=invoice_id,
        uuid=uuid4(),
        issue_datetime=datetime.now(timezone.utc),
        currency="SAR",
        chain_position=chain_position,
    )
    builder.set_seller(
        "Example Store", address=seller_address, vat_id="399999999900003",
        other_id="7003339333", other_id_scheme="CRN",
    )
    builder.add_payment_means(PaymentMeans("10"))  # 10 = cash
    for line in lines:
        builder.add_line_item(
            description=line["description"], quantity=line["quantity"],
            unit_code="PCE", unit_price=line["unit_price"],
            vat_rate="15", vat_category=VatCategory.STANDARD,
        )
    return builder.build()
