"""Reporting a standard invoice after ZATCA said that clearance is disabled."""
import asyncio
import json
from pathlib import Path

import pytest
from fatoora import (AsyncZatcaClient, Config, HttpResponse, InvoiceOperation, InvoiceOutcome, ReportingStatus,
                     SignedInvoice, ValidationResponse, ZatcaClient)
from fatoora.errors import ApiError, ClearanceDisabledError, ClearedInvoiceError, ErrorKind, InvalidInputError
from test_api_responses import Gateway
from test_async_client import ENV, SIMPLIFIED, STANDARD, pcsid, server

FIXTURES = Path(__file__).resolve().parents[3] / "fatoora-core/tests/fixtures/clearance"
# The example of ZATCA's API specification.
DISABLED = (FIXTURES / "specification-303.json").read_bytes()
REPORTED = b'{"validationResults":{"status":"PASS"},"reportingStatus":"REPORTED"}'


def gateway(monkeypatch, seen, clearance=(303, DISABLED), reporting=(200, REPORTED)):
    def handler(self):
        body = self.rfile.read(int(self.headers["Content-Length"]))
        seen.append((self.path, self.headers["Clearance-Status"], json.loads(body)))
        status, answer = clearance if "clearance" in self.path else reporting
        self.send_response(status)
        self.send_header("Content-Length", str(len(answer)))
        self.end_headers()
        self.wfile.write(answer)
    return server(monkeypatch, handler)


def submit_blocking(invoice, credentials):
    with ZatcaClient(Config(ENV), endpoint=Gateway.endpoint) as client:
        try:
            return client.clear_standard_invoice(invoice, credentials)
        except ClearanceDisabledError:
            return client.report_standard_invoice(invoice, credentials)


def submit_async(invoice, credentials):
    async def main():
        async with AsyncZatcaClient(Config(ENV), endpoint=Gateway.endpoint) as client:
            try:
                return await client.clear_standard_invoice(invoice, credentials)
            except ClearanceDisabledError:
                return await client.report_standard_invoice(invoice, credentials)
    return asyncio.run(main())


both = pytest.mark.parametrize("submit", [submit_blocking, submit_async])


@both
def test_the_caller_reports_the_same_document(monkeypatch, submit):
    seen = []
    invoice = SignedInvoice.from_file(STANDARD)
    with gateway(monkeypatch, seen):
        response = submit(invoice, pcsid())
    assert [(path, status) for path, status, _ in seen] == [
        ("/invoices/clearance/single", "1"), ("/invoices/reporting/single", "0")]
    assert seen[0][2] == seen[1][2] == json.loads(invoice.to_submission_json())
    assert response.outcome is InvoiceOutcome.ACCEPTED
    assert (response.reporting_status, response.clearance_status) == (ReportingStatus.REPORTED, None)
    # Reported, not cleared.
    assert response.cleared_invoice_xml is None
    with pytest.raises(ClearedInvoiceError) as caught:
        response.match_cleared_invoice(invoice)
    assert caught.value.reason == "not_clearance"


@both
@pytest.mark.parametrize("status, body", [
    (303, b""), (303, b"<html>See other</html>"), (303, b'{"message": "See other"}'), (400, DISABLED), (503, DISABLED)])
def test_no_other_answer_leads_to_a_report(monkeypatch, submit, status, body):
    seen = []
    with gateway(monkeypatch, seen, clearance=(status, body)), pytest.raises(ApiError) as caught:
        submit(SignedInvoice.from_file(STANDARD), pcsid())
    assert type(caught.value) is ApiError and caught.value.http_status == status
    assert len(seen) == 1


@both
def test_a_report_never_leads_to_another_request(monkeypatch, submit):
    seen = []
    with gateway(monkeypatch, seen, reporting=(303, DISABLED)), pytest.raises(ApiError) as caught:
        submit(SignedInvoice.from_file(STANDARD), pcsid())
    assert type(caught.value) is ApiError and caught.value.http_status == 303
    assert len(seen) == 2


@pytest.mark.parametrize("options, clearance", [({}, "1"), ({"disable_sandbox_clearance": True}, "0")])
def test_each_call_sends_its_own_clearance_status(monkeypatch, options, clearance):
    invoices = SignedInvoice.from_file(SIMPLIFIED), SignedInvoice.from_file(STANDARD)
    expected = [("/invoices/reporting/single", "0"), ("/invoices/clearance/single", clearance),
                ("/invoices/reporting/single", "0")]

    def blocking():
        with ZatcaClient(Config(ENV), endpoint=Gateway.endpoint, **options) as client:
            client.report_simplified_invoice(invoices[0], pcsid())
            with pytest.raises(ClearanceDisabledError):
                client.clear_standard_invoice(invoices[1], pcsid())
            client.report_standard_invoice(invoices[1], pcsid())

    async def asynchronous():
        async with AsyncZatcaClient(Config(ENV), endpoint=Gateway.endpoint, **options) as client:
            await client.report_simplified_invoice(invoices[0], pcsid())
            with pytest.raises(ClearanceDisabledError):
                await client.clear_standard_invoice(invoices[1], pcsid())
            await client.report_standard_invoice(invoices[1], pcsid())

    for submit in (blocking, lambda: asyncio.run(asynchronous())):
        seen = []
        with gateway(monkeypatch, seen):
            submit()
        assert [(path, status) for path, status, _ in seen] == expected


def test_the_error_and_the_stored_response():
    with pytest.raises(ClearanceDisabledError) as caught:
        ValidationResponse.decode_response(InvoiceOperation.CLEARANCE, HttpResponse(303, {}, DISABLED))
    error = caught.value
    assert isinstance(error, ApiError) and error.kind is ErrorKind.API
    assert (error.http_status, error.is_transient, error.is_unsent) == (303, False, False)
    assert error.details["type"] == "api_clearance_disabled"
    # The same keys as for any other refusal, for code that handles every `ApiError`.
    with pytest.raises(ApiError) as other:
        ValidationResponse.decode_response(InvoiceOperation.CLEARANCE, HttpResponse(303, {}, b'{"message": "See other"}'))
    assert error.details.keys() == other.value.details.keys()
    assert error.details["response"] == json.loads(DISABLED)
    # A conflict is a duplicate only for simplified invoices.
    assert ValidationResponse.decode_response(InvoiceOperation.REPORTING, HttpResponse(409, {}, b"")).outcome is InvoiceOutcome.DUPLICATE
    with pytest.raises(ApiError):
        ValidationResponse.decode_response(InvoiceOperation.STANDARD_REPORTING, HttpResponse(409, {}, b""))


def test_only_a_standard_invoice_can_be_prepared():
    with ZatcaClient(Config(ENV)) as client:
        request = client.prepare_report_standard_invoice(SignedInvoice.from_file(STANDARD), pcsid())
        assert request.operation is InvoiceOperation.STANDARD_REPORTING
        with pytest.raises(InvalidInputError) as caught:
            client.prepare_report_standard_invoice(SignedInvoice.from_file(SIMPLIFIED), pcsid())
    assert caught.value.details["reason"] == "invoice_not_standard" and caught.value.is_unsent
