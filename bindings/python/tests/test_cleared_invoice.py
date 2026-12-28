"""Matching a cleared invoice, with a sandbox answer and a synthetic one."""
import base64
import json
from pathlib import Path

import pytest
from fatoora import ClearedInvoice, HttpResponse, InvoiceOperation, SignedInvoice, ValidationResponse
from fatoora.errors import ApiError, ClearedInvoiceError, ErrorKind, FatooraError, InvalidInputError, ParseError

FIXTURES = Path(__file__).resolve().parents[3] / "fatoora-core/tests/fixtures/clearance"
SUBMITTED = (FIXTURES / "submitted.xml").read_bytes().decode()
SANDBOX = (FIXTURES / "sandbox-202.json").read_bytes()
SYNTHETIC = (FIXTURES / "synthetic-200.json").read_bytes()


def decode(body, status=200, operation=InvoiceOperation.CLEARANCE):
    return ValidationResponse.decode_response(operation, HttpResponse(status, {}, body))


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
    with cleared.signer_certificate as signer:
        assert base64.b64encode(signer.to_der()).decode() in cleared.xml
        key = signer.public_key_spki_der
        assert key[0] == 0x30 and key in signer.to_der()
        if body is SYNTHETIC:
            # A P-256 key, like that of the simulation: bytes to compare, but no key to sign with.
            with pytest.raises(InvalidInputError):
                signer.public_key
        else:
            assert signer.public_key.to_spki_der() == key
    if body is SYNTHETIC:
        assert cleared.verify_signature() is None
    else:
        with pytest.raises(ClearedInvoiceError) as caught:
            cleared.verify_signature()
        assert (caught.value.reason, caught.value.field) == ("invalid_signature", None)
        # Nothing was sent, so there is no status.
        assert caught.value.http_status is None and not caught.value.is_unsent
    cleared.close()


def changed(**fields):
    return json.dumps({**json.loads(SYNTHETIC), **fields})


@pytest.mark.parametrize("fields, reason, field", [
    ({"clearedInvoice": 5}, "unreadable_response", None),
    ({"clearedInvoice": "!!!"}, "invalid_base64", None),
    ({"clearedInvoice": "PEludm9pY2U+"}, "invalid_xml", None),
    ({"clearedInvoice": base64.b64encode(SUBMITTED.replace("Acme Inc", "Other").encode()).decode()},
     "field_mismatch", "seller"),
    ({"clearedInvoice": base64.b64encode(SUBMITTED.encode()).decode()}, "missing_signature", None),
])
def test_cleared_invoice_problems(fields, reason, field):
    with pytest.raises(ClearedInvoiceError) as caught:
        decode(changed(**fields).encode(), 208).match_cleared_invoice(SignedInvoice.from_xml(SUBMITTED))
    error = caught.value
    assert isinstance(error, ParseError) and error.kind is ErrorKind.PARSE
    assert error.details["type"] == "api_cleared_invoice"
    assert (error.reason, error.field, error.http_status) == (reason, field, 208)


@pytest.mark.parametrize("status, body", [(200, changed(clearedInvoice=None)), (208, "")])
def test_an_accepted_clearance_can_come_without_the_invoice(status, body):
    with decode(body.encode(), status) as response:
        assert response.match_cleared_invoice(SignedInvoice.from_xml(SUBMITTED)) is None


def test_a_duplicate_that_breaks_off_does_not_look_like_one_without_the_invoice():
    with decode(SYNTHETIC.rstrip()[:-1], 208) as response:
        with pytest.raises(ClearedInvoiceError) as caught:
            response.match_cleared_invoice(SignedInvoice.from_xml(SUBMITTED))
        assert (caught.value.reason, caught.value.http_status) == ("unreadable_response", 208)
        with pytest.raises(ClearedInvoiceError):
            response.cleared_invoice_xml


def test_only_an_accepted_clearance_matches():
    submitted = SignedInvoice.from_xml(SUBMITTED)
    with pytest.raises(ApiError) as caught:
        decode(changed(clearanceStatus="NOT_CLEARED").encode()).match_cleared_invoice(submitted)
    assert caught.value.details["outcome"] == "rejected"
    with pytest.raises(ClearedInvoiceError) as caught:
        decode(SYNTHETIC, operation=InvoiceOperation.COMPLIANCE).match_cleared_invoice(submitted)
    assert caught.value.reason == "not_clearance"
    with pytest.raises(TypeError, match="match_cleared_invoice"):
        ClearedInvoice()
    submitted.close()
    with pytest.raises((FatooraError, RuntimeError, ValueError)):
        decode(SYNTHETIC).match_cleared_invoice(submitted)
