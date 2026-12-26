"""Pricing, VAT, credit note and prepayment recipes. Each section adds to creation.py."""
from decimal import Decimal
from fatoora import (Address, Adjustment, InvoiceBuilder, InvoiceSubType, InvoiceTypeKind,
                     LineItemBuilder, OriginalInvoiceRef, Party, PaymentMeans, TaxExemption,
                     VatBreakdown, VatCategory)

HEADER = dict(
    id="INV-1002", uuid="0a1f4f6e-6c0a-4b0f-9b53-6a3f0f6f2c11",
    issue_datetime="2026-10-26T09:30:00Z", currency="SAR", invoice_counter=2,
    previous_invoice_hash="NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==",
    vat_category=VatCategory.STANDARD,
    seller=Party("Example Store", Address("SA", "Riyadh", "King Fahd Road", "1234", "12222",
                                          additional_number="5678", district="Olaya"),
                 vat_id="399999999900003"),
)


def new_invoice() -> InvoiceBuilder:
    builder = InvoiceBuilder(InvoiceTypeKind.TAX, InvoiceSubType.SIMPLIFIED, **HEADER)
    return builder.add_payment_means(PaymentMeans("10"))


def add_notebooks(builder: InvoiceBuilder) -> None:
    builder.add_line_item("Notebook", "2", "PCE", "50", "15", VatCategory.STANDARD)


def price_per_pack() -> InvoiceBuilder:
    builder = new_invoice()
    # --8<-- [start:price-per-pack]
    item = (
        LineItemBuilder()
        .set_item_name("Notebook")
        .set_invoiced_quantity("25")
        .set_invoiced_quantity_unit_code("PCE")
        .set_item_net_price("100")  # SAR 100 for ...
        .set_item_price_base_quantity("10")  # ... every 10 units
        .set_vat_category(VatCategory.STANDARD)
        .set_vat_rate("15")
        .add_allowance(Adjustment("10", reason="Volume discount"))
        .build()
    )
    builder.add_item(item)
    # --8<-- [end:price-per-pack]
    return builder


def document_discount() -> InvoiceBuilder:
    builder = new_invoice()
    add_notebooks(builder)
    # --8<-- [start:document-discount]
    builder.add_allowance(
        Adjustment("10", reason="Loyalty discount"), VatCategory.STANDARD, "15",
    )
    # --8<-- [end:document-discount]
    return builder


def mixed_vat() -> InvoiceBuilder:
    builder = new_invoice()
    builder.add_line_item("Notebook", "2", "PCE", "50", "15", VatCategory.STANDARD)
    # --8<-- [start:mixed-vat]
    builder.add_line_item("Medicine", "1", "PCE", "50", "0", VatCategory.ZERO)
    builder.add_tax_exemption(
        VatCategory.ZERO, "0",
        TaxExemption("VATEX-SA-35", "Medicines and medical equipment"),
    )
    # --8<-- [end:mixed-vat]
    return builder


def credit_note() -> InvoiceBuilder:
    header = HEADER
    # --8<-- [start:credit-note]
    builder = InvoiceBuilder(
        InvoiceTypeKind.CREDIT_NOTE, InvoiceSubType.SIMPLIFIED,
        original_invoice=OriginalInvoiceRef("INV-1001"),
        original_invoice_reason="Return of goods",
        **header,  # A new ID, UUID, time, counter and previous hash.
    )
    # --8<-- [end:credit-note]
    builder.add_payment_means(PaymentMeans("10"))
    add_notebooks(builder)
    return builder


def prepayment() -> InvoiceBuilder:
    builder = new_invoice()
    add_notebooks(builder)
    # --8<-- [start:prepayment]
    advance = (
        LineItemBuilder()
        .set_item_name("Advance payment")
        .set_invoiced_quantity("0")
        .set_invoiced_quantity_unit_code("PCE")
        .set_item_net_price("0")
        .set_vat_category(VatCategory.STANDARD)
        .set_vat_rate("15")
        .add_document_reference(OriginalInvoiceRef(
            "PRE-1001", uuid="b2a43c49-3aab-4e3b-9d67-0da45a5e33cc",
            issue_date="2026-10-25", issue_time="09:00:00Z", document_type_code="386",
        ))
        .add_tax_subtotal(VatBreakdown(VatCategory.STANDARD, "15", "20", "3", TaxExemption()))
        .build()
    )
    builder.add_item(advance)
    builder.set_prepaid_amount("23")
    # --8<-- [end:prepayment]
    return builder


for recipe, vat, payable in [
    (price_per_pack, "36", "276"),
    (document_discount, "13.50", "103.50"),
    (mixed_vat, "15", "165"),
    (credit_note, "15", "115"),
    (prepayment, "15", "92"),
]:
    totals = recipe().build().totals
    assert (totals.tax_amount, totals.payable_amount) == (Decimal(vat), Decimal(payable))
    print(f"{recipe.__name__.replace('_', '-')}: VAT {totals.tax_amount}, payable {totals.payable_amount}")
