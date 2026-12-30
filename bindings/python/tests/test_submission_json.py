"""The submission JSON: storing a signed invoice and restoring it without a signing key."""
import base64
import json
import re
from pathlib import Path

import pytest

from fatoora import Certificate, FinalizedInvoice, InvalidInputError, InvoiceSigner, SignedInvoice, SigningKey

FIXTURES = Path(__file__).resolve().parents[3] / "fatoora-core/tests/fixtures/submissions"


@pytest.mark.parametrize("kind", ["simplified-invoice", "standard-credit"])
def test_the_json_of_an_earlier_release_restores_the_exact_invoice(kind):
    text = (FIXTURES / f"{kind}-0.8.0.json").read_text()
    stored = json.loads(text)
    signed = SignedInvoice.from_submission_json(text)
    assert signed.xml.encode() == base64.b64decode(stored["invoice"])
    assert (signed.uuid, signed.invoice_hash) == (stored["uuid"], stored["invoiceHash"])
    written = signed.to_submission_json()
    assert json.loads(written) == stored
    assert SignedInvoice.from_xml(signed.xml).to_submission_json() == written


def test_a_signed_invoice_with_blank_text_can_be_restored():
    parity = FIXTURES.parent / "sdk-parity"
    xml = (parity / "cases/simplified-invoice/input.xml").read_text()
    xml = re.sub("(<cbc:(?:BuildingNumber|Note)[^>]*>)[^<]+", r"\1", xml)
    keys = parity / "credentials"
    signer = InvoiceSigner(Certificate.from_der((keys / "certificate.der").read_bytes()),
                           SigningKey.from_der((keys / "private-key.der").read_bytes()))
    signed = FinalizedInvoice.from_xml(xml).sign(signer)
    restored = SignedInvoice.from_submission_json(signed.to_submission_json())
    assert restored.xml == signed.xml
    assert restored.seller.address.building_number == ""


@pytest.mark.parametrize("change,reason", [
    ({"uuid": "other"}, "uuid_mismatch"),
    ({"invoiceHash": "other"}, "invoice_hash_mismatch"),
    ({"invoice": "<Invoice/>"}, "invalid_invoice_encoding"),
    ({"secret": "SECRET-CONTENT"}, "malformed"),
])
def test_json_that_is_not_an_unchanged_submission_is_refused(change, reason):
    stored = json.loads((FIXTURES / "simplified-invoice-0.8.0.json").read_text())
    with pytest.raises(InvalidInputError) as caught:
        SignedInvoice.from_submission_json(json.dumps(stored | change))
    assert caught.value.details == {"type": "submission_json", "reason": reason}
    assert "SECRET" not in str(caught.value)
