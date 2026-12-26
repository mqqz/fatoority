"""Matching a cleared invoice, with a sandbox answer and a synthetic one."""
import base64
import json
from pathlib import Path

import pytest
from fatoora import ClearedInvoice, InvoiceOperation, SignedInvoice, ValidationResponse
from fatoora.errors import ApiError, CryptoError, FatooraError, InvalidInputError, ParseError, ValidationError, XmlError

FIXTURES = Path(__file__).resolve().parents[3] / "fatoora-core/tests/fixtures/clearance"
SUBMITTED = (FIXTURES / "submitted.xml").read_bytes().decode()
SANDBOX = (FIXTURES / "sandbox-202.json").read_bytes()
SYNTHETIC = (FIXTURES / "synthetic-200.json").read_bytes()


def decode(body, status=200, operation=InvoiceOperation.CLEARANCE):
    return ValidationResponse.decode_response(operation, status, body)


@pytest.mark.parametrize("status, body", [(202, SANDBOX), (200, SYNTHETIC), (208, SYNTHETIC)])
def test_cleared_invoice_matches(status, body):
    submitted = SignedInvoice.from_xml(SUBMITTED)
    with decode(body, status) as response:
        cleared = response.match_cleared_invoice(submitted)
        assert cleared.xml == response.cleared_invoice_xml
    # It outlives the response.
    assert cleared.xml.encode() == base64.b64decode(json.loads(body)["clearedInvoice"])
    assert cleared.uuid == submitted.uuid
    assert cleared.invoice_hash == submitted.invoice_hash
    assert cleared.qr_code in cleared.xml and cleared.qr_code != submitted.qr_code
    assert repr(cleared) == f"ClearedInvoice(uuid='{cleared.uuid}', invoice_hash='{cleared.invoice_hash}')"
    if body is SYNTHETIC:
        assert cleared.verify_signature() is None
    else:
        with pytest.raises(CryptoError) as caught:
            cleared.verify_signature()
        assert caught.value.details["reason"] == "invalid_signature"
    cleared.close()


def changed(**fields):
    return json.dumps({**json.loads(SYNTHETIC), **fields})


@pytest.mark.parametrize("fields, kind, reason, field", [
    ({"clearedInvoice": None}, ParseError, "missing", None),
    ({"clearedInvoice": "!!!"}, ParseError, "invalid_base64", None),
    ({"clearedInvoice": "PEludm9pY2U+"}, XmlError, "invalid_xml", None),
    ({"clearedInvoice": base64.b64encode(SUBMITTED.replace("Acme Inc", "Other").encode()).decode()},
     ValidationError, "field_mismatch", "seller"),
    ({"clearedInvoice": base64.b64encode(SUBMITTED.encode()).decode()}, ValidationError, "missing_signature", None),
])
def test_cleared_invoice_problems(fields, kind, reason, field):
    with pytest.raises(kind) as caught:
        decode(changed(**fields).encode(), 208).match_cleared_invoice(SignedInvoice.from_xml(SUBMITTED))
    details = caught.value.details
    assert details["type"] == "api_cleared_invoice"
    assert (details["reason"], details["field"], details["http_status"]) == (reason, field, 208)


def test_only_an_accepted_clearance_matches():
    submitted = SignedInvoice.from_xml(SUBMITTED)
    with pytest.raises(ApiError) as caught:
        decode(changed(clearanceStatus="NOT_CLEARED").encode()).match_cleared_invoice(submitted)
    assert caught.value.details["outcome"] == "rejected"
    with pytest.raises(InvalidInputError) as caught:
        decode(SYNTHETIC, operation=InvoiceOperation.COMPLIANCE).match_cleared_invoice(submitted)
    assert caught.value.details["reason"] == "not_clearance"
    with pytest.raises(TypeError, match="match_cleared_invoice"):
        ClearedInvoice()
    submitted.close()
    with pytest.raises((FatooraError, RuntimeError, ValueError)):
        decode(SYNTHETIC).match_cleared_invoice(submitted)
