"""``send``, ``HttpResponse`` and what the errors say about a request, in both clients."""
import json
import asyncio
from datetime import timedelta
from email.message import Message
from pathlib import Path
import re
import socket
import time

import httpx
import pytest

import fatoora
from fatoora import (AsyncZatcaClient, Config, Csr, CsrProperties, Environment, HttpResponse, InvoiceOperation,
                     InvoiceOutcome, ProductionCsid, Renewed, SignedInvoice, SigningKey, ValidationResponse,
                     ZatcaClient)
from fatoora.errors import (ApiError, FatooraError, InvalidInputError, NetworkError, ParseError, UnauthorizedError)
from test_api_responses import Gateway, raw_gateway
from test_async_client import (CSID_BODY, CSR_CONFIG, ENV, INVOICE_BODY, OPERATIONS, SIMPLIFIED, ccsid, csr, pcsid,
                               server)

BY_NAME = {name: (arguments, options, body) for name, arguments, options, body in OPERATIONS}


class Blocking:
    """``ZatcaClient`` with the calls that ``Async`` makes in a loop of its own."""
    def __init__(self, **options):
        self.options = {"endpoint": Gateway.endpoint, **options}

    def call(self, name, prepare=False):
        arguments, options, _ = BY_NAME[name]
        with ZatcaClient(Config(ENV), **self.options) as client:
            if not prepare:
                return getattr(client, name)(*arguments(), **options)
            request = getattr(client, f"prepare_{name}")(*arguments(), **options)
            return request, client.send(request)


class Async(Blocking):
    def call(self, name, prepare=False):
        async def main():
            arguments, options, _ = BY_NAME[name]
            async with AsyncZatcaClient(Config(ENV), **self.options) as client:
                if not prepare:
                    return await getattr(client, name)(*arguments(), **options)
                request = getattr(client, f"prepare_{name}")(*arguments(), **options)
                return request, await client.send(request)
        return asyncio.run(main())


both = pytest.mark.parametrize("client", [Blocking, Async])


@both
def test_a_response_is_kept_as_it_arrived(monkeypatch, client):
    answer = (b"HTTP/1.1 503 Test\r\nX-Request-Id: abc-1\r\nX-Name: caf\xe9\r\nRetry-After: 30\r\n"
              b"Content-Length: 6\r\n\r\n\xff\x00down")
    with raw_gateway(monkeypatch, answer):
        request, response = client().call("report_simplified_invoice", prepare=True)
    assert isinstance(response, HttpResponse)
    assert (response.status, response.body, response.is_complete) == (503, b"\xff\x00down", True)
    assert response.headers == [("x-request-id", "abc-1"), ("x-name", "caf\xe9"), ("retry-after", "30"),
                                ("content-length", "6")]
    assert (response.header("X-REQUEST-ID"), response.header("missing")) == ("abc-1", None)
    assert response.retry_after == timedelta(seconds=30)
    assert repr(response) == "HttpResponse(status=503, is_complete=True, exceeded_limit=None)"
    with pytest.raises(ApiError) as caught:
        request.decode_response(response)
    error = caught.value
    assert (error.http_status, error.is_transient, error.is_unsent, error.retry_after) == \
        (503, True, False, timedelta(seconds=30))


@both
@pytest.mark.parametrize("name", BY_NAME)
def test_send_and_decode_is_the_same_as_the_call(monkeypatch, client, name):
    body = BY_NAME[name][2].encode()
    with raw_gateway(monkeypatch, b"HTTP/1.1 200 OK\r\nContent-Length: %d\r\n\r\n" % len(body), body):
        request, response = client().call(name, prepare=True)
        direct = client().call(name)
    assert response.retry_after is None
    decoded = request.decode_response(response)
    again = request.decode(response.status, response.body)
    if body == INVOICE_BODY.encode():
        stored = ValidationResponse.decode_response(request.operation, HttpResponse(response.status, {}, response.body))
        assert {r.outcome for r in (decoded, again, direct, stored)} == {InvoiceOutcome.ACCEPTED}
        return
    assert request.env is ENV
    if name == "renew_csid":
        assert all(isinstance(outcome, Renewed) for outcome in (decoded, again, direct))
        decoded, again, direct = decoded.credentials, again.credentials, direct.credentials
    assert type(decoded) is type(direct)
    assert decoded.secret == again.secret == direct.secret == "issued-secret"


def test_a_prepared_request_shows_no_credentials():
    with ZatcaClient(Config(ENV)) as client, SignedInvoice.from_file(SIMPLIFIED) as invoice:
        request = client.prepare_report_simplified_invoice(invoice, pcsid())
        assert request.method == "POST" and request.url.endswith("/invoices/reporting/single")
        assert request.operation is InvoiceOperation.REPORTING
        headers = dict(request.headers)
        assert headers["Authorization"].startswith("Basic ")
        assert request.body.startswith(b"{")
        assert headers["Authorization"] not in repr(request) and "redacted" in repr(request)
        with pytest.raises(TypeError, match="prepare_"):
            client.send(object())


@pytest.mark.parametrize("headers", [
    {"Retry-After": "120"}, [("retry-after", "120")], httpx.Headers({"retry-after": "120"}), Message(),
])
def test_a_response_from_another_http_client_keeps_its_headers(headers):
    if isinstance(headers, Message):  # As from ``http.client`` and ``urllib``.
        headers["Retry-After"] = "120"
    with ZatcaClient(Config(ENV)) as client:
        request = client.prepare_request_production_csid(ccsid())
    response = HttpResponse(429, headers, b"later")
    assert (response.status, response.body, response.is_complete) == (429, b"later", True)
    assert response.retry_after == timedelta(seconds=120)
    with pytest.raises(ApiError) as caught:
        request.decode_response(response)
    assert caught.value.retry_after == timedelta(seconds=120)
    # The status and body alone do not say how long to wait.
    with pytest.raises(ApiError) as caught:
        request.decode(429, b"later")
    assert caught.value.retry_after is None


def test_a_stored_incomplete_response_is_decoded_without_its_request():
    accepted = b'{"validationResults":{"status":"PASS"},"clearanceStatus":"CLEARED"}'
    decode, clearance = ValidationResponse.decode_response, InvoiceOperation.CLEARANCE
    assert decode(clearance, HttpResponse(200, {}, accepted)).outcome is InvoiceOutcome.ACCEPTED
    assert decode(clearance, HttpResponse(208, {}, b"")).outcome is InvoiceOutcome.DUPLICATE
    # Not the whole answer, even if it looks like one.
    for status, body in [(200, accepted), (208, b""), (208, accepted)]:
        response = HttpResponse(status, {}, body, is_complete=False)
        assert (response.is_complete, response.body) == (False, body)
        with pytest.raises(NetworkError, match="the body is incomplete") as caught:
            decode(clearance, response)
        assert caught.value.http_status == status and caught.value.should_resend_to_confirm
    # This status says enough, and the headers say how long to wait.
    with pytest.raises(ApiError) as caught:
        decode(InvoiceOperation.REPORTING, HttpResponse(503, {"Retry-After": "7"}, b"{", is_complete=False))
    assert (caught.value.http_status, caught.value.retry_after) == (503, timedelta(seconds=7))
    with pytest.raises(TypeError):
        HttpResponse(200, {}, b"", False)  # Named, so that a call says what it means.


def test_a_stored_response_keeps_why_it_is_incomplete():
    accepted = b'{"validationResults":{"status":"PASS"},"reportingStatus":"REPORTED"}'
    decode, reporting = ValidationResponse.decode_response, InvoiceOperation.REPORTING

    def restart(response: HttpResponse) -> HttpResponse:
        """What an application stores, and the response that it makes of it later."""
        wait = response.retry_after
        row = json.dumps([response.status, response.is_complete, response.exceeded_limit,
                          None if wait is None else int(wait.total_seconds())])
        status, is_complete, exceeded_limit, wait = json.loads(row)
        headers = {} if wait is None else {"Retry-After": str(wait)}
        return HttpResponse(status, headers, response.body, is_complete=is_complete, exceeded_limit=exceeded_limit)

    def facts(response: HttpResponse):
        try:
            return decode(reporting, response).outcome
        except FatooraError as error:
            return (type(error), error.details["type"], error.details.get("limit"), error.is_transient,
                    error.should_resend_to_confirm, error.retry_after)

    too_large = HttpResponse(200, {}, accepted, exceeded_limit=16)
    assert (too_large.is_complete, too_large.exceeded_limit) == (False, 16)
    assert repr(too_large) == "HttpResponse(status=200, is_complete=False, exceeded_limit=16)"
    assert facts(too_large) == (NetworkError, "api_response_too_large", 16, False, True, None)
    cut = HttpResponse(208, {}, b"{", is_complete=False)
    assert (cut.is_complete, cut.exceeded_limit) == (False, None)
    assert facts(cut)[1:4] == ("api_response_read", None, True)
    dated = {"Date": "Mon, 28 Dec 2026 10:00:00 GMT", "Retry-After": "Mon, 28 Dec 2026 10:01:30 GMT"}
    slow = HttpResponse(429, dated, b"")
    assert facts(slow)[3:] == (True, True, timedelta(seconds=90))
    duplicate = HttpResponse(409, {}, b"")
    assert (duplicate.exceeded_limit, facts(duplicate)) == (None, InvoiceOutcome.DUPLICATE)
    for response in (too_large, cut, slow, duplicate, HttpResponse(409, {}, b"{", exceeded_limit=16)):
        assert facts(restart(response)) == facts(response)
    for limit in (True, "16", 1.5):
        with pytest.raises(TypeError):
            HttpResponse(200, {}, b"", exceeded_limit=limit)


@pytest.mark.parametrize("status, headers, body", [(-1, {}, b""), (70000, {}, b""), (200, {"a": 1}, b""), (200, {}, "text")])
def test_a_response_needs_a_status_text_headers_and_bytes(status, headers, body):
    with pytest.raises((TypeError, InvalidInputError)):
        HttpResponse(status, headers, body)


def test_a_language_is_understood_or_refused():
    with ZatcaClient(Config(ENV)) as client, SignedInvoice.from_file(SIMPLIFIED) as invoice:
        def prepare(language):
            return client.prepare_report_simplified_invoice(
                invoice, pcsid(), accept_language=language)
        for language, sent in [(None, "en"), ("en-US", "en"), ("AR", "ar"), ("ar-SA", "ar")]:
            assert dict(prepare(language).headers)["accept-language"] == sent
        with pytest.raises(InvalidInputError) as caught:
            prepare("fr")
    assert caught.value.details["reason"] == "unsupported_language" and caught.value.is_unsent


def test_a_saved_csr_is_read_again():
    saved = csr().to_pem()
    assert Csr.from_pem(saved).to_pem() == saved
    with pytest.raises(InvalidInputError, match="certificate request") as caught:
        Csr.from_pem("no PEM")
    assert caught.value.details["type"] == "csr_decode"


def test_a_saved_csr_and_key_show_that_they_belong_together():
    with SigningKey.generate() as key, SigningKey.generate() as other:
        request = CsrProperties.from_file(CSR_CONFIG).build(key, ENV)
        saved = Csr.from_pem(request.to_pem())
        saved.verify()
        with SigningKey.from_pem(key.to_pem()) as saved_key:
            assert saved.public_key == saved_key.public_key
        assert saved.public_key != other.public_key
        assert key.public_key.to_sec1() == saved.public_key.to_sec1()

        # One changed letter of the organization: the request is read, and does not verify.
        der = request.to_der()
        changed = Csr.from_der(der.replace(b"Maximum", b"Minimum", 1))
        assert changed.public_key == key.public_key
        with pytest.raises(InvalidInputError, match="not signed by the key") as caught:
            changed.verify()
        assert caught.value.details["type"] == "csr_signature"


@both
@pytest.mark.parametrize("cut", ["broken", "stalled", "limit"])
def test_an_incomplete_body_is_kept_but_not_decoded(monkeypatch, client, cut):
    body = INVOICE_BODY.encode()

    def handler(self):
        self.rfile.read(int(self.headers["Content-Length"]))
        self.send_response(200)
        self.send_header("Content-Length", str(len(body) + (0 if cut == "limit" else 100)))
        self.end_headers()
        self.wfile.write(body)
        self.wfile.flush()
        if cut == "stalled":
            time.sleep(1.0)

    options = {"stalled": {"timeout": 0.3}, "limit": {"max_response_bytes": 10}}.get(cut, {})
    with server(monkeypatch, handler):
        request, response = client(**options).call("report_simplified_invoice", prepare=True)
    assert not response.is_complete
    assert response.exceeded_limit == (10 if cut == "limit" else None)
    assert body.startswith(response.body) and (response.body == body) == (cut != "limit")
    with pytest.raises(NetworkError) as caught:
        request.decode_response(response)
    assert caught.value.http_status == 200
    assert not caught.value.is_unsent
    assert caught.value.is_transient == (cut != "limit")
    assert caught.value.should_resend_to_confirm
    if client is Async and cut == "broken":
        assert isinstance(caught.value.__cause__, httpx.HTTPError)


@both
@pytest.mark.parametrize("cut", ["none", "broken", "limit"])
@pytest.mark.parametrize("name", ["request_compliance_csid", "renew_csid", "request_production_csid"])
def test_a_request_with_an_otp_cannot_be_sent_again(monkeypatch, client, cut, name):
    answer = [] if cut == "none" else [b"HTTP/1.1 200 Test\r\nContent-Length: 500\r\nConnection: close\r\n\r\n{"]
    options = {"max_response_bytes": 1} if cut == "limit" else {}
    with raw_gateway(monkeypatch, *answer), pytest.raises(NetworkError) as caught:
        client(**options).call(name)
    error = caught.value
    assert error.http_status == (None if cut == "none" else 200)
    assert not error.is_unsent
    if name == "request_production_csid":
        # The exchange has no OTP, so it is like any other request.
        assert error.details["type"] == {"none": "network", "broken": "api_response_read",
                                         "limit": "api_response_too_large"}[cut]
        assert error.should_resend_to_confirm
        return
    assert error.details["type"] == "api_credentials_response_lost"
    assert error.details["message"]
    assert (error.is_transient, error.should_resend_to_confirm) == (False, False)


@both
@pytest.mark.parametrize("cut", ["broken", "limit"])
@pytest.mark.parametrize("name,status,expected", [
    ("report_simplified_invoice", 200, True), ("report_simplified_invoice", 400, False),
    ("clear_standard_invoice", 303, False), ("report_standard_invoice", 409, False)])
def test_a_refusal_without_its_body_is_still_a_refusal(monkeypatch, client, cut, name, status, expected):
    answer = b"HTTP/1.1 %d Test\r\nContent-Length: 500\r\nConnection: close\r\n\r\n{" % status
    options = {"max_response_bytes": 1} if cut == "limit" else {}
    with raw_gateway(monkeypatch, answer), pytest.raises(NetworkError) as caught:
        client(**options).call(name)
    error = caught.value
    assert error.details["type"] == {"broken": "api_response_read", "limit": "api_response_too_large"}[cut]
    assert (error.http_status, error.should_resend_to_confirm) == (status, expected)


@both
@pytest.mark.parametrize("status,error", [
    (400, ApiError), (401, UnauthorizedError), (403, ApiError), (409, ApiError), (429, ApiError), (500, ApiError)])
def test_a_credential_error_needs_no_body(monkeypatch, client, status, error):
    answer = b"HTTP/1.1 %d Test\r\nRetry-After: 9\r\nContent-Length: 500\r\n\r\n{" % status
    with raw_gateway(monkeypatch, answer):
        for name in ("request_compliance_csid", "request_production_csid"):
            with pytest.raises(error) as caught:
                client().call(name)
            assert caught.value.http_status == status
            assert caught.value.retry_after == (timedelta(seconds=9) if status not in (401,) else None)
            # ZATCA takes the OTP of the first request once. The exchange has none.
            has_otp = name == "request_compliance_csid"
            assert caught.value.is_transient == (status >= 429 and not has_otp)
            assert not (has_otp and caught.value.should_resend_to_confirm)


@both
def test_a_refused_connection_is_unsent(monkeypatch, client):
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        port = probe.getsockname()[1]
    with pytest.raises(NetworkError) as caught:
        client(endpoint=f"http://127.0.0.1:{port}").call("report_simplified_invoice")
    error = caught.value
    assert (error.is_unsent, error.is_transient, error.http_status, error.retry_after) == (True, True, None, None)
    assert not error.should_resend_to_confirm  # ZATCA cannot have it, so there is nothing to confirm.
    # The same server hangs up after it has read the request: ZATCA could have it.
    with raw_gateway(monkeypatch), pytest.raises(NetworkError) as caught:
        client().call("report_simplified_invoice")
    assert not caught.value.is_unsent and caught.value.is_transient
    assert caught.value.should_resend_to_confirm


@pytest.mark.parametrize("operation,status,body,expected", [
    ("REPORTING", 200, INVOICE_BODY, False),
    ("REPORTING", 409, "", False),
    ("REPORTING", 200, '{"validationResults": {}}', True),
    ("STANDARD_REPORTING", 200, '{"validationResults": {}}', True),
    ("CLEARANCE", 200, '{"validationResults": {}}', True),
    ("COMPLIANCE", 200, '{"validationResults": {}}', False),  # A check neither reports nor clears.
    ("REPORTING", 200, "<html>", True),
    ("REPORTING", 503, "", True),
    ("REPORTING", 429, "", True),
    ("REPORTING", 400, "", False),
    ("REPORTING", 401, "", False),
    ("STANDARD_REPORTING", 409, "", False),  # Uncertain, but sending it again does not settle that.
])
def test_when_to_send_the_same_invoice_again(operation, status, body, expected):
    try:
        response = ValidationResponse.decode_response(InvoiceOperation[operation], HttpResponse(status, {}, body.encode()))
    except FatooraError as error:
        assert error.should_resend_to_confirm is expected
        return
    assert response.should_resend_to_confirm is expected
    try:
        response.ensure_accepted()
    except ApiError as error:
        assert error.should_resend_to_confirm is expected
    else:
        assert not expected


def test_a_failure_of_an_injected_client_may_have_been_sent_before():
    async def refuse(request):
        raise httpx.ConnectError("refused")

    async def main():
        async with httpx.AsyncClient(transport=httpx.MockTransport(refuse)) as http:
            async with AsyncZatcaClient(Config(ENV), http_client=http) as client:
                await client.request_production_csid(ccsid())

    with pytest.raises(NetworkError) as caught:
        asyncio.run(main())
    assert not caught.value.is_unsent


@both
def test_a_request_goes_only_where_it_was_prepared_for(client):
    with ZatcaClient(Config(ENV)) as other:
        request = other.prepare_request_production_csid(ccsid())
    with pytest.raises(InvalidInputError) as caught:
        if client is Blocking:
            ZatcaClient(Config(ENV), endpoint="http://127.0.0.1:9").send(request)
        else:
            async def main():
                async with AsyncZatcaClient(Config(ENV), endpoint="http://127.0.0.1:9") as target:
                    with pytest.raises(TypeError, match="prepare_"):
                        await target.send(object())
                    await target.send(request)
            asyncio.run(main())
    assert caught.value.details["reason"] == "endpoint_mismatch"
    assert caught.value.is_unsent


@pytest.mark.parametrize("below", [True, False])
@both
def test_an_endpoint_below_another_is_not_the_same(client, below):
    with ZatcaClient(Config(ENV), endpoint="http://127.0.0.1:9/api" + "/simulation" * below) as other:
        request = other.prepare_request_production_csid(ccsid())
    target = "http://127.0.0.1:9/api" + "/simulation" * (not below)
    with pytest.raises(InvalidInputError) as caught:
        if client is Blocking:
            ZatcaClient(Config(ENV), endpoint=target).send(request)
        else:
            async def main():
                async with AsyncZatcaClient(Config(ENV), endpoint=target) as other:
                    await other.send(request)
            asyncio.run(main())
    assert caught.value.details["reason"] == "endpoint_mismatch"


def test_wrong_environment_and_encoding_are_told_apart():
    with ZatcaClient(Config(ENV)) as client, SignedInvoice.from_file(SIMPLIFIED) as invoice:
        with pytest.raises(InvalidInputError) as caught:
            client.report_simplified_invoice(invoice, ProductionCsid(Environment.SIMULATION, token="t", secret="s"))
    assert caught.value.details["reason"] == "environment_mismatch" and caught.value.is_unsent
    broken = CSID_BODY.encode().replace(b"issued-secret", b"issued-\xff-secret")
    with pytest.raises(ParseError) as caught:
        ProductionCsid.decode_response(ENV, HttpResponse(200, {}, broken))
    assert caught.value.details["type"] == "api_response_encoding"
    assert "secret" not in str(caught.value)


@both
def test_a_wrong_input_of_a_request_is_unsent(client):
    def attempt(use):
        """Run ``use(client, prepared request, invoice)``, which must fail before anything is sent."""
        async def main():
            kind = ZatcaClient if client is Blocking else AsyncZatcaClient
            target = kind(Config(ENV), endpoint="http://127.0.0.1:9")
            with pytest.raises(FatooraError) as caught:
                outcome = use(target, target.prepare_request_production_csid(ccsid()), SignedInvoice.from_file(SIMPLIFIED))
                if client is Async:
                    await outcome
            return caught.value
        return asyncio.run(main())

    def closed(call, thing):
        thing._native = thing._handle = None
        return call()

    for use in (
        lambda c, request, invoice: c.request_compliance_csid(csr(), "12\x003"),
        lambda c, request, invoice: c.request_compliance_csid(csr(), "12\n3"),
        lambda c, request, invoice: closed(lambda: c.request_production_csid(ccsid()), c),
        lambda c, request, invoice: closed(lambda: c.send(request), c),
        lambda c, request, invoice: closed(lambda: c.send(request), request),
        lambda c, request, invoice: closed(lambda: c.report_simplified_invoice(
            invoice, pcsid()), invoice),
    ):
        error = attempt(use)
        assert (error.http_status, error.is_unsent, error.is_transient) == (None, True, False), error


def test_reading_an_answer_says_nothing_about_the_request():
    response = ValidationResponse.decode_response(InvoiceOperation.REPORTING, HttpResponse(200, {}, INVOICE_BODY.encode()))
    response.close()
    for use in (lambda: response.outcome, lambda: SignedInvoice.from_xml("<nope/>")):
        with pytest.raises(FatooraError) as caught:
            use()
        assert not caught.value.is_unsent


@both
def test_a_very_long_wait_is_capped(monkeypatch, client):
    answer = b"HTTP/1.1 429 Test\r\nRetry-After: 99999999999999\r\nContent-Length: 0\r\n\r\n"
    with raw_gateway(monkeypatch, answer):
        request, response = client().call("report_simplified_invoice", prepare=True)
    with pytest.raises(ApiError) as caught:
        request.decode_response(response)
    assert caught.value.retry_after == response.retry_after == timedelta(seconds=0xFFFF_FFFF)


@both
def test_an_invoice_error_needs_no_body(monkeypatch, client):
    answer = b"HTTP/1.1 429 Test\r\nRetry-After: 9\r\nContent-Length: 500\r\n\r\n{"
    with raw_gateway(monkeypatch, answer), pytest.raises(ApiError) as caught:
        client().call("report_simplified_invoice")
    assert (caught.value.http_status, caught.value.retry_after) == (429, timedelta(seconds=9))


def test_errors_that_are_not_about_a_request():
    error = FatooraError("mine")
    assert (error.http_status, error.is_transient, error.is_unsent, error.retry_after) == (None, False, False, None)
    assert not error.should_resend_to_confirm


@both
def test_the_documented_example_stores_the_answer(monkeypatch, client):
    page = (Path(__file__).resolve().parents[3] / "docs/sdk/reference/api-client.md").read_text()
    [example] = [block for block in re.findall(r"^    ```python\n(.*?)^    ```", page, re.S | re.M) if "client.send(" in block]
    example = re.sub("^    ", "", example, flags=re.M)
    if client is Async:
        example = example.replace("client.send(", "loop.run_until_complete(client.send(").replace("(request)\n", "(request))\n", 1)
    kept, body = [], INVOICE_BODY.encode()
    with raw_gateway(monkeypatch, b"HTTP/1.1 200 OK\r\nContent-Length: %d\r\n\r\n" % len(body), body):
        loop = asyncio.new_event_loop()
        target = (ZatcaClient if client is Blocking else AsyncZatcaClient)(Config(ENV), endpoint=Gateway.endpoint)
        names = {**vars(fatoora), "client": target, "loop": loop, "invoice": SignedInvoice.from_file(SIMPLIFIED),
                 "credentials": pcsid(), "store": lambda *answer: kept.append(answer)}
        exec(example, names)
        if client is Async:
            loop.run_until_complete(target.aclose())
        loop.close()
    [(operation, response)] = kept
    assert (operation, response.status, response.body) == (InvoiceOperation.REPORTING, 200, body)
    stored = ValidationResponse.decode_response(operation, HttpResponse(response.status, {}, response.body))
    assert stored.outcome is InvoiceOutcome.ACCEPTED
