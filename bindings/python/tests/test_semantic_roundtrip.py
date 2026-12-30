from datetime import date
from decimal import Decimal
from pathlib import Path

from fatoora import (Address, Adjustment, TaxExemption, VatCategory,
                     FinalizedInvoice, SignedInvoice,
                     compute_invoice_hash)
from test_numeric_contract import builder


def test_new_metadata_crosses_native_binding_and_xml():
    b = builder()
    b.set_delivery(date(2024, 1, 1), "2024-01-02")
    b.set_buyer("المشتري", country_code="SA", city="Riyadh", street="Street", building_number="", postal_code="", vat_id=None)
    reason = TaxExemption("VATEX-SA-29", "إعفاء & <test>")
    b.add_line_item("سلعة", 2, "PCE", "10.1234", 0, VatCategory.EXEMPT,
                    id="original-line", exemption=reason)
    b.add_tax_exemption(VatCategory.EXEMPT, 0, reason)
    b.add_adjustment(Adjustment("1", reason="خصم", reason_code="95", category=VatCategory.EXEMPT,
                                rate=0, exemption=reason))
    b.set_payment_instruction("تحويل")
    b.set_prepaid_amount("1")
    b.set_payable_rounding_amount("-0.01")
    invoice = b.build()
    parsed = FinalizedInvoice.from_xml(invoice.xml)
    assert parsed.actual_delivery_date == date(2024, 1, 1)
    assert parsed.latest_delivery_date == date(2024, 1, 2)
    assert parsed.buyer.name == "المشتري"
    assert parsed.buyer.vat_id is None
    assert parsed.line_items == invoice.line_items
    assert parsed.line_item(0).exemption == reason
    assert parsed.adjustments == invoice.adjustments
    assert parsed.vat_breakdown == invoice.vat_breakdown
    assert parsed.payment_instruction == "تحويل"
    assert parsed.totals == invoice.totals


def test_an_address_without_a_street_and_a_padded_id_can_be_read():
    from test_numeric_contract import builder

    b = builder().set_id(" INV-1 ")
    b.set_seller("Acme", vat_id="399999999900003", address=Address("SA", "Riyadh", "", "1234", "12222"))
    b.add_line_item("item", 1, "PCE", 100, 15, VatCategory.STANDARD)
    built = b.build()
    read = FinalizedInvoice.from_xml(built.xml)
    assert built.id == read.id == "INV-1"
    assert built.seller == read.seller
    assert read.seller.address.street == ""
    assert read.xml == built.xml


def test_signed_import_retains_source_and_raw_hash():
    path = Path(__file__).resolve().parents[3] / "fatoora-core/tests/fixtures/invoices/Standard/Invoice/Exempt Tax Invoice.xml"
    xml = path.read_text()
    signed = SignedInvoice.from_xml(xml)
    assert signed.compute_invoice_hash() == compute_invoice_hash(xml)
    assert signed.xml == xml
    assert compute_invoice_hash(signed.xml) == compute_invoice_hash(xml)
    assert signed.buyer is not None
    assert any(group.exemption.reason_code for group in signed.vat_breakdown)


def test_prepayment_reference_and_tax_breakdown_are_exposed():
    path = Path(__file__).resolve().parents[3] / "fatoora-core/tests/fixtures/invoices/Standard/Invoice/Advance Payment adjustments.xml"
    invoice = FinalizedInvoice.from_xml(path.read_text())
    item = invoice.line_item(1)
    assert item.document_references[0].id == "46531"
    assert item.document_references[0].issue_time == "12:28:17"
    assert item.document_references[0].document_type_code == "386"
    assert item.tax_subtotals[0].taxable_amount == Decimal("1000")
    assert item.tax_subtotals[0].tax_amount == Decimal("150")
    assert FinalizedInvoice.from_xml(invoice.xml).line_items == invoice.line_items


def test_prepayment_lines_are_added_up_and_a_given_total_is_checked():
    from dataclasses import replace
    import pytest
    from fatoora import InvoiceLineItem, OriginalInvoiceRef, ValidationError, VatBreakdown

    original = OriginalInvoiceRef("PRE-1001", issue_date="2026-10-25", issue_time="09:00:00")
    paid = VatBreakdown(VatCategory.STANDARD, "15", "20", "3", TaxExemption())
    zero = VatBreakdown(VatCategory.ZERO, 0, 10, 0, TaxExemption("VATEX-SA-35", "Medicines"))
    mixed = InvoiceLineItem.prepayment("First advance", original, paid, zero)
    second = InvoiceLineItem.prepayment("Second advance", original, paid)
    assert (mixed.quantity, mixed.unit_price, mixed.total_amount, mixed.vat_amount) == (0, 0, 0, 0)
    assert (mixed.vat_category, mixed.vat_rate) == (VatCategory.STANDARD, 15)
    assert mixed.document_references[0].document_type_code == "386"
    assert mixed.document_references[0].id == "PRE-1001"
    assert [group.category for group in mixed.tax_subtotals] == [VatCategory.STANDARD, VatCategory.ZERO]
    assert mixed.tax_subtotals[1].exemption == zero.exemption
    assert mixed.gross_amount is None
    # ZATCA requires the rate on this line, also for the category that can leave it out elsewhere.
    omitted = VatBreakdown(VatCategory.OUT_OF_SCOPE, 0, 10, 0, TaxExemption(), omitted_rate=True)
    line = InvoiceLineItem.prepayment("Advance", original, omitted, omitted)
    assert not line.omitted_vat_rate
    assert [group.omitted_rate for group in line.tax_subtotals] == [False, False]

    def invoice(prepaid=None):
        b = builder().add_line_item("Item", 1, "PCE", 100, 15, VatCategory.STANDARD)
        b.add_item(mixed).add_item(second)
        if prepaid is not None:
            b.set_prepaid_amount(prepaid)
        return b.build()

    for given in (None, 56):
        totals = invoice(given).totals
        assert (totals.prepaid_amount, totals.payable_amount) == (56, 59)
    for wrong in (0, "55.99"):
        with pytest.raises(ValidationError) as error:
            invoice(wrong)
        issue = error.value.details["issues"][0]
        assert (issue["field"], issue["kind"]) == ("prepaid_amount", "mismatch")

    # Also a line that was read is checked, and every breakdown of it.
    xml = invoice().xml
    for before, after in ((">3.00<", ">1.00<"), (">56.00<", ">54.00<"), (">59.00<", ">61.00<")):
        assert before in xml
        xml = xml.replace(before, after, 1)
    read = FinalizedInvoice.from_xml(xml).line_item(1)
    assert read.tax_subtotals[0].tax_amount == 1
    for line in (InvoiceLineItem.prepayment("Advance", original, zero, replace(paid, tax_amount=0)), read):
        with pytest.raises(ValidationError) as error:
            builder().add_item(line).build()
        issue = error.value.details["issues"][0]
        assert (issue["field"], issue["kind"]) == ("vat_breakdown_tax_amount", "mismatch")
        assert (issue["line_item_index"], issue["expected"]) == (0, "3")

    with pytest.raises(ValidationError):
        InvoiceLineItem.prepayment(" ", original, paid)
    for arguments in ((original,), (original, "20"), ("PRE-1001", paid)):
        with pytest.raises(TypeError):
            InvoiceLineItem.prepayment("Advance", *arguments)


def test_repeated_adjustment_classifications_can_be_rebuilt():
    from dataclasses import replace
    import xml.etree.ElementTree as ET
    import pytest
    from fatoora.errors import FatooraError

    exemption = TaxExemption("VATEX-SA-29", "إعفاء & <test>")
    adjustment = Adjustment(Decimal("1"), "رسوم &", "95", charge=True, category=VatCategory.EXEMPT,
                            rate=Decimal("0"), exemption=exemption)
    source = builder()
    source.add_line_item("item", 1, "PCE", 100, 0, VatCategory.EXEMPT)
    source.add_adjustment(adjustment)
    invoice = source.build()
    xml = invoice.xml
    root = ET.fromstring(xml)
    ns = {"cac": "urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2"}
    category = root.find("cac:AllowanceCharge/cac:TaxCategory", ns)
    # Duplicate the original XML category without rewriting namespace prefixes.
    start = xml.index("<cac:TaxCategory>", xml.index("<cac:AllowanceCharge>"))
    end = xml.index("</cac:TaxCategory>", start) + len("</cac:TaxCategory>")
    assert category is not None
    for count in [2, 3, 1]:
        parsed = FinalizedInvoice.from_xml(xml[:start] + xml[start:end] * count + xml[end:])
        restored = parsed.adjustments[0]
        parsed.close()
        assert restored == replace(adjustment, tax_category_count=count)
        b = builder()
        b.add_line_item("item", 1, "PCE", 100, 0, VatCategory.EXEMPT)
        for invalid_count in [-1, 1 << 128]:
            with pytest.raises((TypeError, OverflowError)):
                b.add_adjustment(replace(restored, tax_category_count=invalid_count))
        b.add_adjustment(restored)
        for invalid_count in [0, 1025]:
            with pytest.raises(FatooraError):
                b.add_adjustment(replace(restored, tax_category_count=invalid_count))
        rebuilt = b.build()
        assert rebuilt.adjustments == [restored]
        assert rebuilt.totals == invoice.totals
        output = ET.fromstring(rebuilt.xml)
        assert len(output.findall("cac:AllowanceCharge/cac:TaxCategory", ns)) == count
        assert FinalizedInvoice.from_xml(rebuilt.xml).adjustments == [restored]


def test_optional_line_builder_and_repeated_metadata():
    from fatoora import Address, Identifier, LineItemBuilder, Party, PaymentMeans, OriginalInvoiceRef
    line = LineItemBuilder()
    line.set_item_name("case of items")
    line.set_invoiced_quantity("30")
    line.set_invoiced_quantity_unit_code("PCE")
    line.set_item_net_price("100")
    line.set_item_gross_price("120")
    line.set_item_price_discount("20")
    line.set_item_price_base_quantity("12")
    line.set_item_price_base_quantity_unit_code("PCE")
    line.set_vat_category(VatCategory.STANDARD)
    line.set_vat_rate("15")
    line.set_item_seller_identifier("SKU", None)
    line.add_allowance(Adjustment.percent_of("250", "10").with_reason("discount", "95"))
    line.add_charge(Adjustment("5").with_reason("freight"))
    item = line.build()
    assert item.total_amount == Decimal("230")
    b = builder()
    b.add_item(item)
    b.add_note("one", language="en")
    b.add_note("اثنان")
    b.add_payment_means(PaymentMeans("30", ("first",)).with_instruction_note("second").with_account("account", "net 30"))
    b.set_seller(Party("Acme", Address("SA", "Riyadh", "King Fahd", "1234", "12222"), vat_id="399999999900003",
                       identifiers=(Identifier("7003339333", "CRN"), Identifier("secondary", "OTH"))))
    b.add_billing_reference(OriginalInvoiceRef("original"))
    b.set_purchase_order_id("PO")
    b.set_contract_id("CON")
    b.set_buyer(Party("buyer", identifiers=(Identifier("buyer-id", "NAT"),)))
    b.add_allowance(Adjustment.percent_of("230", "10"), VatCategory.STANDARD, "15")
    invoice = b.build()
    restored = FinalizedInvoice.from_xml(invoice.xml)
    assert restored.line_items == invoice.line_items
    assert restored.adjustments == invoice.adjustments
    assert restored.line_item(0).item_price_base_quantity == Decimal("12")
    assert [note.text for note in restored.notes] == ["one", "اثنان"]
    assert restored.payment_means[-1].payment_terms == "net 30"
    assert restored.billing_references[0].id == "original"
    assert restored.purchase_order_id == "PO"
    assert restored.contract_id == "CON"
    assert restored.buyer.address is None
    assert restored.buyer.identifiers[0].value == "buyer-id"
    assert restored.seller.identifiers[-1].value == "secondary"
    assert restored.payment_means[-1].instruction_notes == ("first", "second")
    assert restored.line_item(0).item_seller_identifier == Identifier("SKU")
    assert restored.issue_time == "12:30:00Z"


def test_percentage_adjustment_keeps_repeated_tax_categories():
    adjustment = Adjustment.percent_of(100, 10, category=VatCategory.STANDARD, rate=15,
                                       tax_category_count=3)
    assert adjustment.amount == Decimal("10")
    b = builder()
    b.add_line_item("item", 1, "PCE", 100, 15, VatCategory.STANDARD)
    b.add_adjustment(adjustment)
    invoice = b.build()
    assert invoice.adjustments == [adjustment]
    assert FinalizedInvoice.from_xml(invoice.xml).adjustments == [adjustment]


def test_python_party_setters_expose_province():
    b = builder()
    b.set_seller("Seller", country_code="SA", city="Riyadh", street="Street", building_number="1234", postal_code="12222",
                 vat_id="399999999900003", province="Riyadh Province")
    b.set_buyer("Buyer", country_code="SA", city="Jeddah", street="Street", building_number="", postal_code="", province="Makkah Province")
    b.add_line_item("item", 1, "PCE", 100, 15, VatCategory.STANDARD)
    restored = FinalizedInvoice.from_xml(b.build().xml)
    assert restored.seller.address.province == "Riyadh Province"
    assert restored.buyer.address.province == "Makkah Province"


def test_native_optional_string_is_str_or_none():
    from fatoora import _native
    address = _native.Address.new("SA", "Riyadh", "Street", "1234", "12222", None, None, None)
    assert address.province() is None
    assert address.with_province("Riyadh Province").province() == "Riyadh Province"


def test_out_of_scope_adjustment_without_rate_survives_rebuild():
    adjustment = Adjustment(10, charge=True, category=VatCategory.OUT_OF_SCOPE, rate=0, omitted_rate=True)
    b = builder()
    b.add_line_item("item", 1, "PCE", 100, 0, VatCategory.OUT_OF_SCOPE)
    b.add_adjustment(adjustment)
    invoice = b.build()
    restored = FinalizedInvoice.from_xml(invoice.xml)
    assert restored.adjustments == [adjustment]
    assert restored.xml == invoice.xml


def test_line_tax_presence_survives_python_value_rebuild():
    import itertools
    import xml.etree.ElementTree as ET

    ns = {"cac": "urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2",
          "cbc": "urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2"}
    source = builder()
    source.add_line_item("item", 1, "PCE", 100, 0, VatCategory.OUT_OF_SCOPE)
    xml = source.build().xml
    for rate_present, tax_present, gross_present in itertools.product([False, True], repeat=3):
        if not tax_present and gross_present:
            continue
        root = ET.fromstring(xml)
        line = root.find("cac:InvoiceLine", ns)
        category = line.find("cac:Item/cac:ClassifiedTaxCategory", ns)
        tax = line.find("cac:TaxTotal", ns)
        if not rate_present:
            category.remove(category.find("cbc:Percent", ns))
        if not tax_present:
            line.remove(tax)
        elif not gross_present:
            tax.remove(tax.find("cbc:RoundingAmount", ns))
        parsed = FinalizedInvoice.from_xml(ET.tostring(root, encoding="unicode"))
        item = parsed.line_item(0)
        assert item.omitted_vat_rate == (not rate_present)
        assert item.omitted_tax_amount == (not tax_present)
        assert item.omitted_gross_amount == (not gross_present)
        # Issue 201: the amount with VAT is the one in the XML, and None without one.
        assert item.gross_amount == (item.total_amount + item.vat_amount if gross_present else None)
        rebuilt = builder()
        rebuilt.add_item(item)
        result = rebuilt.build()
        assert result.line_item(0) == item
        regenerated = ET.fromstring(result.xml).find("cac:InvoiceLine", ns)
        def values(node):
            return (node.tag, tuple(sorted(node.attrib.items())), (node.text or "").strip(), tuple(values(child) for child in node))
        assert values(regenerated) == values(line)


def test_breakdown_rate_absence_survives_all_python_entrypoints():
    from fatoora import VatBreakdown
    from dataclasses import replace
    import pytest

    group = VatBreakdown(VatCategory.OUT_OF_SCOPE, Decimal(0), Decimal(100), Decimal(0),
                         TaxExemption(), omitted_rate=True)
    for use_value in [False, True]:
        b = builder()
        b.add_line_item("item", 1, "PCE", 100, 0, VatCategory.OUT_OF_SCOPE,
                        tax_subtotals=(group,))
        original = b.build()
        rebuilt = builder()
        if use_value:
            rebuilt.add_item(original.line_item(0))
        else:
            rebuilt.add_line_item("item", 1, "PCE", 100, 0, VatCategory.OUT_OF_SCOPE,
                                  tax_subtotals=original.line_item(0).tax_subtotals)
        rebuilt.add_vat_breakdown(group)
        output = rebuilt.build().xml
        import xml.etree.ElementTree as ET
        ns = {"cac": "urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2",
              "cbc": "urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2"}
        categories = ET.fromstring(output).findall(".//cac:TaxSubtotal/cac:TaxCategory", ns)
        assert len(categories) == 2
        assert all(category.find("cbc:Percent", ns) is None for category in categories)
        parsed = FinalizedInvoice.from_xml(output)
        assert parsed.vat_breakdown == [group]
        assert parsed.line_item(0).tax_subtotals == (group,)
    from fatoora.errors import FatooraError
    with pytest.raises(FatooraError):
        builder().add_vat_breakdown(replace(group, category=VatCategory.STANDARD))


def test_presence_flags_reject_hidden_values_and_keep_explicit_zeroes():
    from dataclasses import replace
    import pytest
    from fatoora.errors import FatooraError

    b = builder()
    b.add_line_item("item", 1, "PCE", 100, 15, VatCategory.STANDARD)
    item = b.build().line_item(0)
    with pytest.raises(ValueError, match="omitted VAT rate"):
        builder().add_item(replace(item, omitted_vat_rate=True))
    with pytest.raises(FatooraError):
        builder().add_item(replace(item, omitted_tax_amount=True))
    with pytest.raises(FatooraError):
        builder().add_item(replace(item, vat_rate=Decimal(0), omitted_vat_rate=True))
