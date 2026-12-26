"""An invoice outlives the program that issued it: a lost answer, a restart, the same document again.

Each function stands for one run of the program and only gets a folder. The Rust client has this
workflow in ``interop/consumer``. Here it also runs through ``AsyncZatcaClient``, which sends with
httpx instead.
"""
import asyncio
import json
from pathlib import Path

import pytest

from fatoora import (AsyncZatcaClient, ChainPosition, ClearanceMode, Config, InvoiceOperation, InvoiceOutcome,
                     NetworkError, SignedInvoice, ValidationResponse, ZatcaClient)
from test_api_responses import Gateway
from test_async_client import ENV, pcsid, server

FIXTURES = Path(__file__).resolve().parents[3] / "fatoora-core/tests/fixtures"


def issue(folder):
    signed = SignedInvoice.from_file(FIXTURES / "issuance/first-invoice.xml")
    validated = signed.validate_for_issuance(ChainPosition.first())
    (folder / "submission.json").write_text(validated.invoice.to_submission_json(), encoding="utf-8")


def store(folder, request, response):
    if response.is_complete:
        (folder / "answer.body").write_bytes(response.body)
        (folder / "answer.json").write_text(json.dumps([request.operation.name, response.status]))


def submit(folder):
    invoice = SignedInvoice.from_submission_json((folder / "submission.json").read_text(encoding="utf-8"))
    with ZatcaClient(Config(ENV), endpoint=Gateway.endpoint) as client:
        request = client.prepare_report_simplified_invoice(invoice, pcsid(), clearance=ClearanceMode.DISABLED)
        store(folder, request, client.send(request))


def submit_async(folder):
    async def main():
        invoice = SignedInvoice.from_submission_json((folder / "submission.json").read_text(encoding="utf-8"))
        async with AsyncZatcaClient(Config(ENV), endpoint=Gateway.endpoint) as client:
            request = client.prepare_report_simplified_invoice(invoice, pcsid(), clearance=ClearanceMode.DISABLED)
            store(folder, request, await client.send(request))
    asyncio.run(main())


def stored_answer(folder):
    operation, status = json.loads((folder / "answer.json").read_text())
    return ValidationResponse.decode_response(InvoiceOperation[operation], status, (folder / "answer.body").read_bytes())


@pytest.mark.parametrize("submit", [submit, submit_async])
def test_a_lost_answer_is_resolved_by_sending_the_same_document(monkeypatch, tmp_path, submit):
    received = []
    duplicate = b'{"validationResults": {"status": "PASS"}, "reportingStatus": "NOT_REPORTED"}'

    def handler(self):
        received.append(self.rfile.read(int(self.headers["Content-Length"])))
        self.close_connection = True
        if len(received) > 1:  # The first time ZATCA keeps the invoice, but the answer is lost.
            self.send_response(409)
            self.send_header("Connection", "close")
            self.send_header("Content-Length", str(len(duplicate)))
            self.end_headers()
            self.wfile.write(duplicate)

    issue(tmp_path)
    submission = (tmp_path / "submission.json").read_bytes()
    with server(monkeypatch, handler):
        with pytest.raises(NetworkError) as caught:
            submit(tmp_path)
        error = caught.value
        # Nobody knows whether ZATCA has it, and the client did not try again by itself.
        assert (error.http_status, error.is_unsent, error.is_transient) == (None, False, True)
        assert len(received) == 1 and not (tmp_path / "answer.json").exists()
        submit(tmp_path)

    assert received == [submission, submission]
    answer = stored_answer(tmp_path)
    assert (answer.outcome, answer.http_status) == (InvoiceOutcome.DUPLICATE, 409)
    answer.ensure_accepted()
