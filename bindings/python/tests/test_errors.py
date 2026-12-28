import pytest

from fatoora import InvoiceBuilder, InvoiceSubType, InvoiceTypeKind
from fatoora.errors import ErrorKind, FatooraError, ValidationError


def test_validation_issues_cross_the_ffi_boundary():
    builder = InvoiceBuilder(InvoiceTypeKind.TAX, InvoiceSubType.SIMPLIFIED)
    with pytest.raises(ValidationError) as caught:
        builder.build()
    error = caught.value
    assert error.code == 2
    assert error.kind == ErrorKind.VALIDATION
    assert error.details["type"] == "invoice_validation"
    assert any(issue["field"] == "seller" for issue in error.details["issues"])
    assert all("kind" in issue for issue in error.details["issues"])


def test_unknown_codes_and_details_remain_available():
    details = {"type": "future_error", "new_field": ["some value"]}
    error = FatooraError.from_code(999, "future message", details)
    assert type(error) is FatooraError
    assert error.code == 999
    assert error.kind is None
    assert error.details == details
    assert str(error) == "future message"
    assert error.message == "future message"


@pytest.mark.parametrize("kind", list(ErrorKind))
def test_every_kind_has_its_own_subclass(kind):
    from fatoora import errors

    name = "".join(part.capitalize() for part in kind.name.split("_")) + "Error"
    error_type = getattr(errors, name)
    error = FatooraError.from_code(int(kind), "message")
    assert type(error) is error_type
    assert (error.code, error.kind, error.details) == (int(kind), kind, {})
    direct = error_type("message")
    assert (direct.code, direct.kind) == (int(kind), kind)




def test_invalid_key_uses_shared_input_classification():
    from fatoora.api import SigningKey
    from fatoora.errors import InvalidInputError

    with pytest.raises(InvalidInputError) as caught:
        SigningKey.from_pem("invalid key")
    assert caught.value.details["type"] == "key_decode"


def test_decimal_error_keeps_its_details():
    from fatoora import VatCategory
    from fatoora.errors import InvalidInputError

    builder = InvoiceBuilder(InvoiceTypeKind.TAX, InvoiceSubType.SIMPLIFIED)
    with pytest.raises(InvalidInputError) as caught:
        builder.add_line_item("item", "not-a-number", "PCE", "1", "15", VatCategory.STANDARD)
    assert caught.value.details["type"] == "invalid_decimal"


def test_imported_invoice_validation_keeps_structured_issues():
    from pathlib import Path
    import re
    from fatoora import FinalizedInvoice

    fixture = Path(__file__).resolve().parents[3] / "fatoora-core/tests/fixtures/invoices/sample-simplified-invoice.xml"
    xml = re.sub(r"(<cbc:Percent>)[^<]*(</cbc:Percent>)", r"\g<1>-1\g<2>", fixture.read_text())
    with pytest.raises(ValidationError) as caught:
        FinalizedInvoice.from_xml(xml)
    assert caught.value.details["type"] == "invoice_validation"
    assert caught.value.details["issues"][0]["field"] == "line_item_vat_rate"
    assert caught.value.details["issues"][0]["kind"] == "out_of_range"
    assert caught.value.details["issues"][0]["line_item_index"] == 0



@pytest.mark.parametrize("method, field", [
    ("add_allowance", "invoice_level_discount"), ("add_charge", "invoice_level_charge")])
def test_a_wrong_document_adjustment_is_named_by_its_kind(method, field):
    from decimal import Decimal
    from fatoora import Adjustment, VatCategory

    builder = InvoiceBuilder(InvoiceTypeKind.TAX, InvoiceSubType.SIMPLIFIED)
    wrong = Adjustment(Decimal("5"), base_amount=Decimal("100"), percentage=Decimal("10"))
    with pytest.raises(ValidationError) as caught:
        getattr(builder, method)(wrong, VatCategory.STANDARD, "15")
    assert caught.value.details["issues"] == [{
        "field": field, "kind": "mismatch", "line_item_index": None, "supplied": "5", "expected": "10"}]


def test_blank_ids_are_named():
    from fatoora import LineItemBuilder, VatCategory

    builder = InvoiceBuilder(InvoiceTypeKind.TAX, InvoiceSubType.SIMPLIFIED)
    builder.set_purchase_order_id("  ").set_contract_id("")
    with pytest.raises(ValidationError) as caught:
        builder.build()
    empty = {issue["field"] for issue in caught.value.details["issues"] if issue["kind"] == "empty"}
    assert empty == {"purchase_order_id", "contract_id"}

    line = LineItemBuilder()
    line.set_item_name("Pen")
    line.set_invoiced_quantity("1")
    line.set_item_net_price("1")
    line.set_vat_category(VatCategory.STANDARD)
    line.set_vat_rate("15")
    line.set_item_seller_identifier(" ", None)
    with pytest.raises(ValidationError) as caught:
        line.build()
    [issue] = caught.value.details["issues"]
    assert (issue["field"], issue["kind"]) == ("line_item_seller_identifier", "empty")


def test_a_character_that_xml_cannot_have_is_named():
    from test_numeric_contract import builder
    from fatoora import VatCategory

    b = builder().add_note("Thank\x1dyou")
    b.add_line_item("Pen\x1d", 1, "PCE", 1, 15, VatCategory.STANDARD)
    with pytest.raises(ValidationError) as caught:
        b.build()
    assert [(i["field"], i["kind"], i["line_item_index"]) for i in caught.value.details["issues"]] == [
        ("note", "invalid_format", None), ("line_item_description", "invalid_format", 0)]


def test_a_changed_signed_invoice_names_the_failed_check():
    from pathlib import Path
    from fatoora import SignedInvoice
    from fatoora.errors import InvalidInputError

    fixture = Path(__file__).resolve().parents[3] / \
        "fatoora-core/tests/fixtures/sdk-parity/cases/simplified-invoice/sdk-signed.xml"
    with pytest.raises(InvalidInputError) as caught:
        SignedInvoice.from_xml(fixture.read_text().replace("<cbc:ProfileID>", " <cbc:ProfileID>"))
    assert caught.value.details["type"] == "invoice_integrity"
    [finding] = caught.value.details["findings"]
    assert (finding["code"], finding["layer"]) == ("SIGNATURE_DIGEST", "signature")


def test_generated_error_is_owned_and_preserves_missing_property():
    import gc
    from fatoora import CsrProperties
    from fatoora.errors import InvalidInputError
    with pytest.raises(InvalidInputError) as caught:
        CsrProperties.from_str("csr.common.name=example")
    details = caught.value.details
    del caught
    gc.collect()
    assert details["type"] == "missing_property"
    assert details["key"]


@pytest.mark.parametrize("cls,builtin", [
    ("InvalidInputError", ValueError),
    ("IoError", OSError),
])
def test_error_classes_also_subclass_builtin_exceptions(cls, builtin):
    import pickle
    from fatoora import errors

    error_type = getattr(errors, cls)
    assert issubclass(error_type, builtin)
    assert issubclass(error_type, FatooraError)
    details = {"type": "io", "path": "/tmp/x"}
    code = 6 if cls == "IoError" else 1
    error = error_type("file not found", details=details)
    assert str(error) == "file not found"
    assert error.args == ("file not found",)
    assert error.code == code
    assert error.kind == ErrorKind(code)
    assert error.details == details
    assert type(FatooraError.from_code(code, "m")) is error_type
    # The keyword constructor must not be reinterpreted as errno/strerror/filename.
    if builtin is OSError:
        assert error.errno is None and error.strerror is None and error.filename is None
    e = error_type("only message")
    assert str(e) == "only message" and e.args == ("only message",)
    restored = pickle.loads(pickle.dumps(error))
    assert type(restored) is error_type
    assert (str(restored), restored.args, restored.code, restored.details) == (
        "file not found", ("file not found",), code, details)


def test_missing_invoice_file_is_catchable_as_oserror():
    from fatoora import FinalizedInvoice

    with pytest.raises(OSError) as caught:
        FinalizedInvoice.from_file("/nonexistent/fatoora/invoice.xml")
    assert isinstance(caught.value, FatooraError)
