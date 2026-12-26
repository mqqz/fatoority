"""Invoice counter and previous invoice hash as one chain position."""
from __future__ import annotations

import base64
from pathlib import Path

import pytest

from fatoora import (ChainPosition, FinalizedInvoice, InvoiceBuilder, InvoiceSigner, InvoiceSubType,
                     InvoiceTypeKind, PaymentMeans, SignedInvoice, ValidationError, VatCategory)

FIXTURES = Path(__file__).resolve().parents[3] / "fatoora-core/tests/fixtures"
CREDENTIALS = FIXTURES / "sdk-parity/credentials"
SIGNED_XML = FIXTURES / "invoices/sample-simplified-invoice.xml"
INITIAL = "NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ=="
HASH = base64.b64encode(bytes(range(32))).decode()


def build(**fields) -> FinalizedInvoice:
    return (InvoiceBuilder(InvoiceTypeKind.TAX, InvoiceSubType.SIMPLIFIED, id="INV-1", uuid="invoice-1",
                           issue_datetime="2024-01-01T12:30:00Z", currency="SAR",
                           vat_category=VatCategory.STANDARD, **fields)
            .set_seller("Acme", vat_id="399999999900003", country_code="SA", city="Riyadh", street="King Fahd",
                        building_number="1234", postal_code="12222")
            .add_payment_means(PaymentMeans("10"))
            .add_line_item("item", 2, "PCE", 50, 15, VatCategory.STANDARD)
            .build())


def issues(function, *args, **kwargs):
    with pytest.raises(ValidationError) as caught:
        function(*args, **kwargs)
    assert caught.value.details["type"] == "invoice_validation"
    return [(issue["field"], issue["kind"]) for issue in caught.value.details["issues"]]


def test_positions_follow_each_other():
    position = ChainPosition.first()
    assert (position.invoice_counter, position.previous_invoice_hash) == (1, INITIAL)
    assert repr(position) == f"ChainPosition(invoice_counter=1, previous_invoice_hash='{INITIAL}')"
    signer = InvoiceSigner.from_der((CREDENTIALS / "certificate.der").read_bytes(),
                                    (CREDENTIALS / "private-key.der").read_bytes())
    for counter in (1, 2, 3):
        invoice = build(chain_position=position)
        invoice.ensure_chain_position(position)
        signed = invoice.sign(signer)
        signed.ensure_chain_position(position)
        assert signed.invoice_counter == counter
        position = ChainPosition.after_invoice(signed)
        stored = ChainPosition.after(counter, signed.invoice_hash)
        assert position.invoice_counter == stored.invoice_counter == counter + 1
        assert position.previous_invoice_hash == stored.previous_invoice_hash == signed.invoice_hash


def test_unusable_predecessors_are_refused():
    counter, hash_ = ("invoice_counter", "out_of_range"), ("previous_invoice_hash", "invalid_format")
    assert issues(ChainPosition.after, 0, HASH) == [counter]
    assert issues(ChainPosition.after, 2**64 - 1, HASH) == [counter]
    assert issues(ChainPosition.after, 1, INITIAL) == [hash_]
    assert issues(ChainPosition.after, 0, "hash") == [counter, hash_]
    with pytest.raises(TypeError):
        ChainPosition.after(-1, HASH)
    with pytest.raises(TypeError, match="ChainPosition.first"):
        ChainPosition()


def test_mismatches_are_reported_separately():
    position = ChainPosition.after(41, HASH)
    counter, hash_ = ("invoice_counter", "mismatch"), ("previous_invoice_hash", "mismatch")
    assert issues(build(invoice_counter=41, previous_invoice_hash=HASH).ensure_chain_position, position) == [counter]
    assert issues(build(invoice_counter=42, previous_invoice_hash=INITIAL).ensure_chain_position, position) == [hash_]
    assert issues(SignedInvoice.from_file(SIGNED_XML).ensure_chain_position, position) == [counter, hash_]
    # The builder refuses separate values that contradict the position.
    assert issues(build, chain_position=position, invoice_counter=41) == [counter]
    assert issues(build, chain_position=position, previous_invoice_hash=INITIAL) == [hash_]
    assert build(chain_position=position, invoice_counter=42).previous_invoice_hash == HASH
