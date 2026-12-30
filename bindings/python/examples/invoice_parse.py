from __future__ import annotations

from datetime import datetime, timezone
from uuid import UUID

from fatoora import (
    Address,
    ChainPosition,
    FinalizedInvoice,
    InvoiceBuilder,
    InvoiceSubType,
    InvoiceTypeKind,
    PaymentMeans,
    VatCategory,
)


def main() -> None:
    builder = InvoiceBuilder(
        InvoiceTypeKind.TAX,
        InvoiceSubType.SIMPLIFIED,
        id="INV-42",
        uuid=UUID("123e4567-e89b-12d3-a456-426614174000"),
        issue_datetime=datetime(2023, 11, 14, 22, 13, 20, tzinfo=timezone.utc),
        currency="SAR",
        # After invoice 41, whose counter and hash you stored.
        chain_position=ChainPosition.after(41, "2F8o6QJsKIIA4rfVz8negGoDCr5FYgZh6A1rUAxIl5o="),
    )
    address = Address("SAU", "Riyadh", "King Fahd", "1234", "12222")
    invoice = (
        builder.set_seller("Acme Inc", address=address, vat_id="399999999900003")
        .add_payment_means(PaymentMeans("10"))
        .add_line_item(
            description="Item",
            quantity="1.0",
            unit_code="PCE",
            unit_price="100.0",
            vat_rate="15.0",
            vat_category=VatCategory.STANDARD,
        )
        .build()
    )
    parsed = FinalizedInvoice.from_xml(invoice.xml)
    print("items", parsed.line_item_count)
    print("totals", parsed.totals)
    print("seller", parsed.seller.name, parsed.seller.address.city)


if __name__ == "__main__":
    main()
