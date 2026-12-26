"""``AsyncZatcaClient`` against the loopback gateway of the blocking client's tests."""
import asyncio
import base64
import gzip
from contextlib import contextmanager
from functools import partial
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
from pathlib import Path
import re
import runpy
import socket
import sys
from threading import Thread
import time
import tracemalloc

import httpx
import pytest

import fatoora
from fatoora import (AsyncZatcaClient, ClearanceMode, ComplianceCsid, ComplianceRequired, Config, CsrProperties, Environment,
                     InvoiceOutcome, ProductionCsid, Renewed, ReportingStatus, SignedInvoice, SigningKey,
                     ZatcaClient)
from fatoora.errors import ApiError, InvalidInputError, NetworkError, ParseError, UnauthorizedError
from test_api_responses import OVERSIZED, Gateway, gateway, raw_gateway

FIXTURES = Path(__file__).resolve().parents[3] / "fatoora-core/tests/fixtures"
SIMPLIFIED = FIXTURES / "invoices/sample-simplified-invoice.xml"
STANDARD = FIXTURES / "invoices/Standard/Invoice/Standard_Invoice.xml"
CSR_CONFIG = FIXTURES / "csr-configs/csr-config-example-EN.properties"
ENV = Environment.NON_PRODUCTION
INVOICE_BODY = json.dumps({"validationResults": {"status": "PASS"}, "reportingStatus": "REPORTED",
                           "clearanceStatus": "CLEARED"})
CSID_BODY = json.dumps({"requestID": 1234567890, "binarySecurityToken": "issued-token", "secret": "issued-secret",
                        "dispositionMessage": "ISSUED"})
# Headers set by the HTTP stack rather than by the prepared request.
TRANSPORT_HEADERS = {"host", "user-agent", "accept", "accept-encoding", "connection"}


def run(coroutine):
    return asyncio.run(coroutine)


def csr():
    with SigningKey.generate() as key:
        return CsrProperties.from_file(CSR_CONFIG).build(key, ENV)


def ccsid():
    return ComplianceCsid(ENV, token="test-token", secret="test-secret", request_id="1234567890")


def pcsid():
    return ProductionCsid(ENV, token="test-token", secret="test-secret")


# Each operation: (name, arguments, keyword arguments, gateway body, invoice operation).
OPERATIONS = [
    ("request_compliance_csid", lambda: (csr(), "123345"), {}, CSID_BODY),
    ("request_production_csid", lambda: (ccsid(),), {}, CSID_BODY),
    ("renew_csid", lambda: (pcsid(), csr(), "123345", "ar"), {}, CSID_BODY),
    ("check_invoice_compliance", lambda: (SignedInvoice.from_file(SIMPLIFIED), ccsid()), {}, INVOICE_BODY),
    ("report_simplified_invoice", lambda: (SignedInvoice.from_file(SIMPLIFIED), pcsid()),
     {"clearance": ClearanceMode.DISABLED, "accept_language": "en"}, INVOICE_BODY),
    ("clear_standard_invoice", lambda: (SignedInvoice.from_file(STANDARD), pcsid()),
     {"clearance": ClearanceMode.ENABLED, "accept_language": "ar"}, INVOICE_BODY),
]


def report(**client_options):
    async def main():
        with SignedInvoice.from_file(SIMPLIFIED) as invoice, pcsid() as credentials:
            async with AsyncZatcaClient(Config(ENV), endpoint=Gateway.endpoint, **client_options) as client:
                return await client.report_simplified_invoice(invoice, credentials, clearance=ClearanceMode.DISABLED)
    return run(main())


@contextmanager
def server(monkeypatch, handler):
    """A loopback gateway whose ``do_POST`` is ``handler(request_handler)``."""
    Handler = type("Handler", (BaseHTTPRequestHandler,), {
        "do_POST": handler, "do_PATCH": handler, "do_GET": handler, "log_message": lambda self, *args: None})
    http = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    thread = Thread(target=http.serve_forever, daemon=True)
    thread.start()
    monkeypatch.setattr(Gateway, "endpoint", f"http://127.0.0.1:{http.server_port}")
    try:
        yield
    finally:
        http.shutdown()
        http.server_close()
        thread.join()


@pytest.mark.parametrize("name,arguments,options,body", OPERATIONS, ids=[op[0] for op in OPERATIONS])
def test_every_method_sends_what_the_blocking_client_sends(monkeypatch, name, arguments, options, body):
    sync_headers, async_headers = {}, {}
    inputs = arguments()  # calls do not consume their inputs
    with gateway(monkeypatch, 200, body, headers=sync_headers):
        with ZatcaClient(Config(ENV), endpoint=Gateway.endpoint) as client:
            expected = getattr(client, name)(*inputs, **options)

    async def main():
        async with AsyncZatcaClient(Config(ENV), endpoint=Gateway.endpoint) as client:
            return await getattr(client, name)(*inputs, **options)

    with gateway(monkeypatch, 200, body, headers=async_headers):
        result = run(main())
    assert type(result) is type(expected)
    if name == "renew_csid":
        assert isinstance(result, Renewed)
        result = result.credentials
    if body is CSID_BODY:
        assert (result.binary_security_token, result.secret, result.request_id) == \
            ("issued-token", "issued-secret", "1234567890")
        assert result.env is ENV
    else:
        assert result.http_status == 200
        assert result.outcome == expected.outcome == InvoiceOutcome.ACCEPTED
        result.ensure_accepted()
    for headers in (sync_headers, async_headers):
        for header in TRANSPORT_HEADERS:
            headers.pop(header, None)
    assert async_headers == sync_headers
    if name != "request_compliance_csid":
        assert async_headers["authorization"] == "Basic " + base64.b64encode(b"test-token:test-secret").decode()


def test_renewal_that_requires_compliance_checks(monkeypatch):
    body = CSID_BODY.replace("ISSUED", "NOT_COMPLIANT")
    current, request = pcsid(), csr()

    async def main():
        async with AsyncZatcaClient(Config(ENV), endpoint=Gateway.endpoint) as client:
            return await client.renew_csid(current, request, "123345")

    with gateway(monkeypatch, 428, body):
        with ZatcaClient(Config(ENV), endpoint=Gateway.endpoint) as client:
            outcomes = [client.renew_csid(current, request, "123345"), run(main())]
    for outcome in outcomes:
        match outcome:
            case ComplianceRequired(credentials):
                assert type(credentials) is ComplianceCsid
                assert credentials.request_id == "1234567890"
                assert credentials.binary_security_token == "issued-token"
            case Renewed():
                pytest.fail("HTTP 428 credentials need compliance checks")
        assert "issued" not in repr(outcome)
        # Code written for 0.8 fails instead of using them, and the outcome is not lost.
        with pytest.raises(AttributeError) as caught:
            outcome.secret
        assert caught.value.obj is outcome


@pytest.mark.parametrize("status, body, reason", [
    (200, CSID_BODY.replace("ISSUED", "NOT_COMPLIANT"), "unexpected_disposition"),
    (428, CSID_BODY, "unexpected_disposition"),
    (428, CSID_BODY.replace("requestID", "id").replace("ISSUED", "NOT_COMPLIANT"), "invalid_field"),
    (428, CSID_BODY[:-2], "malformed_body"),
])
def test_unclear_renewals_are_redacted_errors(monkeypatch, status, body, reason):
    with gateway(monkeypatch, status, body), ZatcaClient(Config(ENV), endpoint=Gateway.endpoint) as client:
        with pytest.raises(ParseError) as caught:
            client.renew_csid(pcsid(), csr(), "123345")
    details = caught.value.details
    assert (details["type"], details["http_status"], details["reason"]) == ("api_renewal_response", status, reason)
    assert "issued-secret" not in f"{caught.value} {details}"


def test_method_signatures_match_the_blocking_client():
    import inspect
    for name, *_ in OPERATIONS:
        method = getattr(AsyncZatcaClient, name)
        assert inspect.iscoroutinefunction(method)
        def shape(function):
            return [(p.name, p.kind, p.default) for p in inspect.signature(function).parameters.values()]
        assert shape(method) == shape(getattr(ZatcaClient, name))


def test_response_bodies_are_decoded_by_the_core(monkeypatch):
    xml = "<Invoice>cleared</Invoice>"
    body = json.dumps({"validationResults": {"status": "PASS"}, "reportingStatus": "REPORTED",
                       "clearedInvoice": base64.b64encode(xml.encode()).decode()})
    with gateway(monkeypatch, 202, body), report() as response:
        assert response.http_status == 202
        assert response.reporting_status is ReportingStatus.REPORTED
        assert response.cleared_invoice_xml == xml


@pytest.mark.parametrize("status", [400, 401, 503])
def test_http_error_statuses_raise_the_core_errors(monkeypatch, status):
    body = json.dumps({"validationResults": {"status": "ERROR"}, "reportingStatus": "NOT_REPORTED"})
    with gateway(monkeypatch, status, body), pytest.raises(UnauthorizedError if status == 401 else ApiError) as caught:
        report()
    assert caught.value.details["type"] == "api_response"
    assert caught.value.details["http_status"] == status
    assert caught.value.details["transient"] == (status == 503)
    assert caught.value.details["body"] == body


def test_duplicate_reporting_resolves_to_a_duplicate_outcome(monkeypatch):
    with gateway(monkeypatch, 409, ""), report() as response:
        assert response.outcome == InvoiceOutcome.DUPLICATE
        response.ensure_accepted()


def test_malformed_success_body_raises_parse_error(monkeypatch):
    with gateway(monkeypatch, 200, "not json"), pytest.raises(ParseError):
        report()


def test_redirects_are_not_followed(monkeypatch):
    seen = []

    def handler(self):
        seen.append(self.path)
        if self.command == "POST":
            self.rfile.read(int(self.headers["Content-Length"]))
            self.send_response(303)
            self.send_header("Location", "/followed")
            self.send_header("Content-Length", "0")
        else:
            self.send_response(200)
            self.send_header("Content-Length", "0")
        self.end_headers()

    with server(monkeypatch, handler), pytest.raises(ApiError) as caught:
        report()
    assert caught.value.details["http_status"] == 303
    assert seen == ["/invoices/reporting/single"]


def test_injected_client_redirect_setting_is_overridden(monkeypatch):
    seen = []

    def handler(self):
        seen.append(self.path)
        self.rfile.read(int(self.headers.get("Content-Length", 0)))
        self.send_response(307)
        self.send_header("Location", "/followed")
        self.send_header("Content-Length", "0")
        self.end_headers()

    async def main():
        async with httpx.AsyncClient(follow_redirects=True) as http:
            return await report_with(http)

    with server(monkeypatch, handler), pytest.raises(ApiError):
        run(main())
    assert seen == ["/invoices/reporting/single"]


async def report_with(http, **options):
    with SignedInvoice.from_file(SIMPLIFIED) as invoice, pcsid() as credentials:
        client = AsyncZatcaClient(Config(ENV), endpoint=Gateway.endpoint, http_client=http, **options)
        return await client.report_simplified_invoice(invoice, credentials, clearance=ClearanceMode.DISABLED)


def test_timeout_raises_network_error(monkeypatch):
    with gateway(monkeypatch, 200, INVOICE_BODY, delay=1.0):
        started = time.monotonic()
        with pytest.raises(NetworkError) as caught:
            report(timeout=0.1)
        assert time.monotonic() - started < 0.9
    assert caught.value.details["type"] == "network"
    assert caught.value.details["transient"] is True
    assert isinstance(caught.value.__cause__, asyncio.TimeoutError)


def test_generous_timeout_still_succeeds(monkeypatch):
    from datetime import timedelta
    with gateway(monkeypatch, 200, INVOICE_BODY), report(timeout=timedelta(seconds=30)) as response:
        assert response.outcome == InvoiceOutcome.ACCEPTED


@pytest.mark.parametrize("timeout,error", [(0, ValueError), (-1, ValueError), (float("nan"), ValueError),
                                           ("5", TypeError), (True, TypeError)])
def test_invalid_timeouts_are_rejected_like_the_blocking_client(timeout, error):
    with pytest.raises(error):
        AsyncZatcaClient(Config(ENV), endpoint=Gateway.endpoint, timeout=timeout)
    with pytest.raises(error):
        ZatcaClient(Config(ENV), endpoint=Gateway.endpoint, timeout=timeout)


def test_injected_client_timeouts_raise_network_error(monkeypatch):
    async def main():
        async with httpx.AsyncClient(timeout=0.1) as http:
            return await report_with(http)

    with gateway(monkeypatch, 200, INVOICE_BODY, delay=1.0), pytest.raises(NetworkError) as caught:
        run(main())
    assert isinstance(caught.value.__cause__, httpx.TimeoutException)


def test_stalled_invoice_body_is_a_response_read_error(monkeypatch):
    def handler(self):
        self.rfile.read(int(self.headers["Content-Length"]))
        self.send_response(200)
        self.send_header("Content-Length", "100")
        self.end_headers()
        self.wfile.flush()
        time.sleep(1.0)

    with server(monkeypatch, handler), pytest.raises(NetworkError) as caught:
        report(timeout=0.2)
    assert caught.value.details == {"type": "api_response_read", "http_status": 200, "transient": True,
                                    "message": caught.value.details["message"]}


def test_truncated_body(monkeypatch):
    def handler(self):
        self.rfile.read(int(self.headers["Content-Length"]))
        self.send_response(401)
        self.send_header("Content-Length", "100")
        self.end_headers()
        self.wfile.write(b'{"partial"')

    # An invoice operation reports the failed read.
    with server(monkeypatch, handler), pytest.raises(NetworkError) as caught:
        report()
    assert caught.value.details["type"] == "api_response_read"
    assert caught.value.details["http_status"] == 401

    # A CSID operation decodes an empty body, as the native client does.
    async def renew():
        async with AsyncZatcaClient(Config(ENV), endpoint=Gateway.endpoint) as client:
            return await client.renew_csid(pcsid(), csr(), "123345")

    with server(monkeypatch, handler), pytest.raises(UnauthorizedError) as caught:
        run(renew())
    assert caught.value.details["type"] == "api_unauthorized"


def test_truncated_credential_body_is_a_transient_read_error(monkeypatch):
    def handler(self):
        self.rfile.read(int(self.headers["Content-Length"]))
        self.send_response(200)
        self.send_header("Content-Length", "100")
        self.end_headers()
        self.wfile.write(b'{"partial"')

    async def renew():
        async with AsyncZatcaClient(Config(ENV), endpoint=Gateway.endpoint) as client:
            return await client.renew_csid(pcsid(), csr(), "123345")

    with server(monkeypatch, handler), pytest.raises(NetworkError) as caught:
        run(renew())
    assert caught.value.details["type"] == "api_response_read"
    assert caught.value.details["transient"] is True


def test_transport_failure_raises_network_error(monkeypatch):
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        port = probe.getsockname()[1]
    monkeypatch.setattr(Gateway, "endpoint", f"http://127.0.0.1:{port}")
    with pytest.raises(NetworkError) as caught:
        report()
    assert caught.value.code == 7
    assert caught.value.details["type"] == "network"
    assert caught.value.details["diagnostics"][0]["message"]
    assert caught.value.details["transient"] is True
    assert isinstance(caught.value.__cause__, httpx.TransportError)


@pytest.mark.parametrize("endpoint", ["localhost:8080", "ftp://127.0.0.1", "http://user:hidden@127.0.0.1"])
def test_unusable_endpoint_is_rejected_like_the_blocking_client(endpoint):
    for client in (AsyncZatcaClient, ZatcaClient):
        with pytest.raises(InvalidInputError) as caught:
            client(Config(ENV), endpoint=endpoint)
        assert caught.value.details == {"type": "client_config", "reason": "invalid_endpoint", "transient": False}
        assert "hidden" not in str(caught.value)


def test_preparation_errors_are_raised_before_sending(monkeypatch):
    async def main():
        async with AsyncZatcaClient(Config(ENV), endpoint=Gateway.endpoint) as client:
            with SignedInvoice.from_file(SIMPLIFIED) as invoice:
                await client.report_simplified_invoice(
                    invoice, ProductionCsid(Environment.SIMULATION, token="t", secret="s"),
                    clearance=ClearanceMode.DISABLED)

    monkeypatch.setattr(Gateway, "endpoint", "http://127.0.0.1:9")
    with pytest.raises(fatoora.InternalError) as caught:
        run(main())
    assert caught.value.details["type"] == "client_state"


def test_clearance_is_a_required_clearance_mode():
    async def main(**options):
        async with AsyncZatcaClient(Config(ENV), endpoint=Gateway.endpoint) as client:
            await client.report_simplified_invoice(None, None, **options)

    with pytest.raises(TypeError, match="'clearance'"):
        run(main())
    with pytest.raises(TypeError, match="ClearanceMode"):
        run(main(clearance=True))


def test_owned_http_client_is_closed():
    async def main():
        async with AsyncZatcaClient(Config(ENV), endpoint=Gateway.endpoint) as client:
            http = client._http
            assert not http.is_closed
        assert http.is_closed
        await client.aclose()  # idempotent
        with pytest.raises(InvalidInputError, match="closed"):
            await client.request_production_csid(ccsid())
        assert repr(client) == "<AsyncZatcaClient closed>"

    run(main())


def test_injected_http_client_is_reused_and_left_open(monkeypatch):
    requests = []

    async def record(request):
        requests.append(request)

    async def main():
        async with httpx.AsyncClient(event_hooks={"request": [record]}) as http:
            async with AsyncZatcaClient(Config(ENV), endpoint=Gateway.endpoint, http_client=http) as client:
                with SignedInvoice.from_file(SIMPLIFIED) as invoice, pcsid() as credentials:
                    for _ in range(2):
                        response = await client.report_simplified_invoice(
                            invoice, credentials, clearance=ClearanceMode.DISABLED)
                        response.ensure_accepted()
            assert not http.is_closed
        assert http.is_closed

    with gateway(monkeypatch, 200, INVOICE_BODY):
        run(main())
    assert len(requests) == 2


def test_http_client_must_be_an_httpx_async_client():
    with pytest.raises(TypeError, match="httpx.AsyncClient"):
        AsyncZatcaClient(Config(ENV), endpoint=Gateway.endpoint, http_client=httpx.Client())


def test_concurrent_requests(monkeypatch):
    async def main():
        async with AsyncZatcaClient(Config(ENV), endpoint=Gateway.endpoint) as client:
            with SignedInvoice.from_file(SIMPLIFIED) as invoice, pcsid() as credentials:
                return await asyncio.gather(*(
                    client.report_simplified_invoice(invoice, credentials, clearance=ClearanceMode.DISABLED)
                    for _ in range(5)))

    started = time.monotonic()
    with gateway(monkeypatch, 200, INVOICE_BODY, delay=0.3):
        responses = run(main())
    assert time.monotonic() - started < 1.2
    assert [r.outcome for r in responses] == [InvoiceOutcome.ACCEPTED] * 5


def test_limits_are_those_of_the_blocking_client():
    async def main():
        async with AsyncZatcaClient(Config(ENV)) as client:
            assert (client._timeout, client._limit) == (60, 16 * 1024 * 1024)
            assert client._http.timeout == httpx.Timeout(None, connect=10)
        async with AsyncZatcaClient(Config(ENV), timeout=5, connect_timeout=0.5, max_response_bytes=9) as client:
            assert (client._timeout, client._limit) == (5, 9)
            assert client._http.timeout == httpx.Timeout(None, connect=0.5)
        async with httpx.AsyncClient() as http:
            for option in ({"connect_timeout": 1}, {"proxy": "http://proxy.example"}, {"proxy": False}):
                with pytest.raises(ValueError, match=next(iter(option))):
                    AsyncZatcaClient(Config(ENV), http_client=http, **option)

    run(main())


@pytest.mark.parametrize("kind", OVERSIZED)
def test_oversized_response_is_a_network_error(monkeypatch, kind):
    with raw_gateway(monkeypatch, *OVERSIZED[kind]), pytest.raises(NetworkError) as caught:
        report(max_response_bytes=2000)
    assert caught.value.details == {"type": "api_response_too_large", "http_status": 200, "limit": 2000,
                                    "transient": False}


@pytest.mark.parametrize("injected", [False, True])
def test_compressed_responses_are_not_expanded(monkeypatch, injected):
    seen = {}
    bomb = gzip.compress(b" " * 50_000_000)

    def answer(handler):
        seen.update(handler.headers.items())
        handler.send_response(200)
        handler.send_header("Content-Encoding", "gzip")
        handler.send_header("Content-Length", str(len(bomb)))
        handler.end_headers()
        handler.wfile.write(bomb)

    async def main():
        if injected:
            async with httpx.AsyncClient(headers={"Accept-Encoding": "gzip"}) as http:
                return await report_with(http, max_response_bytes=1_000_000)
        with SignedInvoice.from_file(SIMPLIFIED) as invoice, pcsid() as credentials:
            async with AsyncZatcaClient(Config(ENV), endpoint=Gateway.endpoint, max_response_bytes=1_000_000) as client:
                return await client.report_simplified_invoice(invoice, credentials, clearance=ClearanceMode.DISABLED)

    with server(monkeypatch, answer):
        tracemalloc.start()
        try:
            # The compressed bytes reach the decoder, as in the blocking client.
            with pytest.raises(ParseError):
                run(main())
            peak = tracemalloc.get_traced_memory()[1]
        finally:
            tracemalloc.stop()
    assert seen["Accept-Encoding"] == "identity"
    assert peak < 10_000_000


def test_a_body_that_a_hook_already_read_is_used():
    async def read(response):
        await response.aread()

    async def main():
        transport = httpx.MockTransport(lambda _: httpx.Response(200, text=INVOICE_BODY))
        async with httpx.AsyncClient(transport=transport, event_hooks={"response": [read]}) as http:
            return await report_with(http)

    assert run(main()).outcome is InvoiceOutcome.ACCEPTED


def test_oversized_credential_error_decodes_from_its_status(monkeypatch):
    async def renew():
        async with AsyncZatcaClient(Config(ENV), endpoint=Gateway.endpoint, max_response_bytes=10) as client:
            return await client.renew_csid(pcsid(), csr(), "123345")

    with gateway(monkeypatch, 401, "x" * 100), pytest.raises(UnauthorizedError):
        run(renew())


def test_ambient_proxy_does_not_receive_plain_text_requests(monkeypatch):
    monkeypatch.setenv("HTTP_PROXY", "http://127.0.0.1:1")
    monkeypatch.delenv("NO_PROXY", raising=False)
    monkeypatch.delenv("no_proxy", raising=False)
    with gateway(monkeypatch, 200, INVOICE_BODY), report() as response:
        assert response.outcome == InvoiceOutcome.ACCEPTED


def test_proxy_receives_the_request(monkeypatch):
    monkeypatch.setenv("NO_PROXY", "*")
    with gateway(monkeypatch, 200, INVOICE_BODY):
        proxy = Gateway.endpoint
        monkeypatch.setattr(Gateway, "endpoint", "http://gateway.invalid")
        assert report(proxy=proxy).outcome is InvoiceOutcome.ACCEPTED
        with pytest.raises(NetworkError):
            report(proxy=False)


def test_the_system_proxy_is_used_for_https_unless_disabled(monkeypatch):
    # The proxy only has to be reached: it refuses the tunnel.
    tunnels = []

    class Proxy(BaseHTTPRequestHandler):
        def do_CONNECT(self):
            tunnels.append(self.path)
            self.send_error(502)

        def log_message(self, *args):
            pass

    http = ThreadingHTTPServer(("127.0.0.1", 0), Proxy)
    thread = Thread(target=http.serve_forever, daemon=True)
    thread.start()
    address = f"http://127.0.0.1:{http.server_port}"
    for name in ("NO_PROXY", "no_proxy", "https_proxy"):
        monkeypatch.delenv(name, raising=False)
    monkeypatch.setattr(Gateway, "endpoint", "https://gateway.invalid")
    try:
        for ambient, options, expected in [(address, {}, 1), (address, {"proxy": False}, 0),
                                           ("http://127.0.0.1:1", {"proxy": address}, 1)]:
            monkeypatch.setenv("HTTPS_PROXY", ambient)
            tunnels.clear()
            with pytest.raises(NetworkError):
                report(**options)
            assert tunnels == ["gateway.invalid:443"] * expected
    finally:
        http.shutdown()
        http.server_close()
        thread.join()


@pytest.mark.parametrize("proxy,error", [("proxy.example:3128", InvalidInputError), (True, TypeError)])
def test_unusable_proxy_is_rejected_like_the_blocking_client(proxy, error):
    for client in (AsyncZatcaClient, ZatcaClient):
        with pytest.raises(error):
            client(Config(ENV), proxy=proxy)


def test_missing_httpx_raises_import_error_with_install_hint():
    # A fresh interpreter where ``import httpx`` fails: importing fatoora still works.
    import subprocess
    import textwrap
    script = textwrap.dedent("""
        import sys
        sys.modules["httpx"] = None
        import fatoora
        assert "AsyncZatcaClient" in fatoora.__all__
        try:
            fatoora.AsyncZatcaClient(fatoora.Config())
        except ImportError as error:
            assert error.name == "httpx", error.name
            print(error)
        else:
            raise AssertionError("AsyncZatcaClient did not raise ImportError")
    """)
    result = subprocess.run([sys.executable, "-c", script], capture_output=True, text=True, timeout=30)
    assert result.returncode == 0, result.stdout + result.stderr
    assert 'pip install "fatoority[async]"' in result.stdout


def test_async_api_example_against_local_gateway(monkeypatch):
    example = Path(__file__).resolve().parents[1] / "examples/api_async.py"
    with gateway(monkeypatch, 200, INVOICE_BODY):
        namespace = runpy.run_path(str(example), run_name="__main__")
    assert namespace["response"].outcome == InvoiceOutcome.ACCEPTED
    namespace["response"].close()


@pytest.mark.parametrize("operation,name,arguments,options", [
    (fatoora.InvoiceOperation.REPORTING, "report_simplified_invoice", lambda: (SignedInvoice.from_file(SIMPLIFIED), pcsid()),
     {"clearance": ClearanceMode.DISABLED}),
    (fatoora.InvoiceOperation.CLEARANCE, "clear_standard_invoice", lambda: (SignedInvoice.from_file(STANDARD), pcsid()),
     {"clearance": ClearanceMode.ENABLED}),
    (fatoora.InvoiceOperation.COMPLIANCE, "check_invoice_compliance", lambda: (SignedInvoice.from_file(SIMPLIFIED), ccsid()), {}),
])
def test_stored_responses_decode_like_the_client(monkeypatch, operation, name, arguments, options):
    forged = json.dumps({**json.loads(INVOICE_BODY), "http_status": 409, "operation": "Clearance"})
    rejected = INVOICE_BODY.replace("PASS", "ERROR").replace("REPORTED", "NOT_REPORTED").replace("CLEARED", "NOT_CLEARED")
    for status, body in [(200, INVOICE_BODY), (200, forged), (200, rejected), (208, rejected), (409, ""),
                         (400, rejected), (503, "down"), (200, "{broken")]:
        def interpret(decode):
            try:
                response = decode()
            except fatoora.FatooraError as error:
                return type(error), str(error), error.details
            return response.http_status, response.outcome, response.reporting_status

        with gateway(monkeypatch, status, body), ZatcaClient(Config(ENV), endpoint=Gateway.endpoint) as client:
            live = interpret(lambda: getattr(client, name)(*arguments(), **options))
        stored = interpret(lambda: fatoora.ValidationResponse.decode_response(operation, status, body.encode()))
        assert stored == live


def test_stored_credential_responses_keep_their_environment_and_kind():
    env = Environment.SIMULATION
    issued = CSID_BODY.encode()
    provisional = issued.replace(b"ISSUED", b"NOT_COMPLIANT")
    renewed = fatoora.decode_renewal_response(env, 200, issued)
    required = fatoora.decode_renewal_response(env, 428, provisional)
    assert isinstance(renewed, Renewed) and isinstance(required, ComplianceRequired)
    for kind, credentials in [
        (ComplianceCsid, ComplianceCsid.decode_response(env, 200, issued)),
        (ProductionCsid, ProductionCsid.decode_response(env, 200, issued)),
        (ProductionCsid, renewed.credentials),
        (ComplianceCsid, required.credentials),
    ]:
        assert type(credentials) is kind
        assert credentials.env is env
        assert credentials.secret == "issued-secret"
    with pytest.raises(ParseError) as error:
        ProductionCsid.decode_response(env, 428, provisional)
    assert "issued-secret" not in str(error.value)
    with pytest.raises(ValueError):
        fatoora.ValidationResponse.decode_response(9, 200, b"")
    # The enums are integers, so a swapped one would be read as another member.
    with pytest.raises(TypeError, match="expected InvoiceOperation"):
        fatoora.ValidationResponse.decode_response(Environment.PRODUCTION, 200, INVOICE_BODY.encode())
    for decode in (ComplianceCsid.decode_response, ProductionCsid.decode_response, fatoora.decode_renewal_response):
        with pytest.raises(TypeError, match="expected Environment"):
            decode(fatoora.InvoiceOperation.CLEARANCE, 200, issued)
        with pytest.raises(ValueError):
            decode(9, 200, issued)


def test_the_documented_hook_keeps_each_answer_with_its_operation(monkeypatch):
    page = (Path(__file__).resolve().parents[3] / "docs/sdk/reference/api-client.md").read_text()
    [example] = [block for block in re.findall(r"```python\n(.*?)```", page, re.S) if "event_hooks" in block]
    kept = []

    async def main():
        namespace = {"httpx": httpx, "AsyncZatcaClient": partial(AsyncZatcaClient, endpoint=Gateway.endpoint), "config": Config(ENV),
                     "InvoiceOperation": fatoora.InvoiceOperation, "store": lambda *answer: kept.append(answer)}
        exec(example, namespace)
        client = namespace["client"]
        with SignedInvoice.from_file(SIMPLIFIED) as simplified, SignedInvoice.from_file(STANDARD) as standard:
            results = await asyncio.gather(
                client.report_simplified_invoice(simplified, pcsid(), clearance=ClearanceMode.DISABLED),
                client.clear_standard_invoice(standard, pcsid(), clearance=ClearanceMode.ENABLED),
                client.check_invoice_compliance(simplified, ccsid()),
                client.request_compliance_csid(csr(), "123345"),
                client.request_production_csid(ccsid()),
                client.renew_csid(pcsid(), csr(), "123345"),
                return_exceptions=True)
        await client.aclose()
        await namespace["http"].aclose()
        return results

    # Only a report can be a duplicate with this status.
    with gateway(monkeypatch, 409, INVOICE_BODY):
        live = run(main())
    assert live[0].outcome == InvoiceOutcome.DUPLICATE
    assert all(isinstance(error, fatoora.FatooraError) for error in live[1:])
    # The answers for credentials have a secret, so they are not with the invoices.
    assert sorted(kept) == [(operation, 409, INVOICE_BODY.encode()) for operation in fatoora.InvoiceOperation]
    for answer in kept:
        if answer[0] == fatoora.InvoiceOperation.REPORTING:
            assert fatoora.ValidationResponse.decode_response(*answer).outcome == InvoiceOutcome.DUPLICATE
        else:
            with pytest.raises(ApiError):
                fatoora.ValidationResponse.decode_response(*answer)
