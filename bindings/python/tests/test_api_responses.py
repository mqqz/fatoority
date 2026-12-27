"""Exercise the public Python API through the shared library and a loopback gateway."""
import base64
from contextlib import contextmanager
from datetime import timedelta
from functools import partial
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
from pathlib import Path
from threading import Thread
import time

import fatoora
import pytest
from fatoora import (ClearanceMode, ClearanceStatus, InvoiceOutcome, MessageType, ProductionCsid,
                     ReportingStatus, SignedInvoice, ValidationStatus, ZatcaClient)
from fatoora.config import Config, Environment
from fatoora.errors import ApiError, NetworkError, ParseError, UnauthorizedError


class Gateway:
    """The address of the running test gateway, for ``endpoint=``."""
    endpoint = None


@contextmanager
def gateway(monkeypatch, status, body, delay=0.0, headers=None):
    class Handler(BaseHTTPRequestHandler):
        def do_POST(self):
            self.rfile.read(int(self.headers["Content-Length"]))
            if headers is not None:
                headers.update((k.lower(), v) for k, v in self.headers.items())
            time.sleep(delay)
            payload = body.encode()
            self.send_response(status)
            self.send_header("Content-Length", str(len(payload)))
            self.end_headers()
            self.wfile.write(payload)
        do_PATCH = do_POST  # credential renewal
        def log_message(self, *args):
            pass
    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    thread = Thread(target=server.serve_forever, daemon=True)
    thread.start()
    monkeypatch.setattr(Gateway, "endpoint", f"http://127.0.0.1:{server.server_port}")
    try:
        yield
    finally:
        server.shutdown()
        server.server_close()
        thread.join()


def report(clearance_options=None, **client_options):
    fixture = Path(__file__).resolve().parents[3] / "fatoora-core/tests/fixtures/invoices/sample-simplified-invoice.xml"
    if clearance_options is None:
        clearance_options = {"clearance": ClearanceMode.DISABLED}
    with SignedInvoice.from_xml(fixture.read_text()) as invoice, \
         ProductionCsid(Environment.NON_PRODUCTION, token="test-token", secret="test-secret") as credentials, \
         ZatcaClient(Config(Environment.NON_PRODUCTION), endpoint=Gateway.endpoint, **client_options) as client:
        return client.report_simplified_invoice(invoice, credentials, accept_language="en", **clearance_options)


@pytest.mark.parametrize("status", [400, 401, 429, 503])
def test_http_error_details_survive_native_boundary(monkeypatch, status):
    body = json.dumps({"validationResults": {"status": "ERROR", "errorMessages": [{"code": "BR-KSA-37"}]}, "reportingStatus": "NOT_REPORTED", "futureField": "preserved"})
    with gateway(monkeypatch, status, body), pytest.raises(UnauthorizedError if status == 401 else ApiError) as caught:
        report()
    details = caught.value.details
    assert details["http_status"] == status
    assert details["transient"] == (status >= 429)
    assert details["body"] == body
    assert details["response"]["futureField"] == "preserved"
    assert details["response"]["validationResults"]["errorMessages"][0]["code"] == "BR-KSA-37"


@pytest.mark.parametrize("body", ["", json.dumps({"validationResults": {"status": "ERROR"}, "reportingStatus": "NOT_REPORTED"})])
def test_duplicate_reporting_is_an_accepted_outcome(monkeypatch, body):
    with gateway(monkeypatch, 409, body), report() as response:
        assert response.http_status == 409
        assert response.outcome == InvoiceOutcome.DUPLICATE
        response.ensure_accepted()


@pytest.mark.parametrize("wire_status,outcome", [("REPORTED", InvoiceOutcome.ACCEPTED), ("NOT_REPORTED", InvoiceOutcome.REJECTED), ("NEW_STATUS", InvoiceOutcome.UNKNOWN)])
def test_receipt_outcome_and_copied_invoice(monkeypatch, wire_status, outcome):
    xml = "<Invoice>\n  exact text\n</Invoice>\n"
    encoded = base64.b64encode(xml.encode()).decode()
    body = json.dumps({"validationResults": {"status": "WARNING", "warningMessages": [{"code": "warning"}]}, "reportingStatus": wire_status, "clearedInvoice": encoded})
    with gateway(monkeypatch, 202, body), report() as response:
        assert response.http_status == 202
        assert response.outcome == outcome
        assert response.reporting_status == wire_status
        assert isinstance(response.reporting_status, ReportingStatus)
        copied = response.cleared_invoice_xml
        assert response.cleared_invoice_base64 == encoded
        if outcome == InvoiceOutcome.ACCEPTED:
            response.ensure_accepted()
        else:
            with pytest.raises(ApiError) as caught:
                response.ensure_accepted()
            assert caught.value.details["outcome"] == outcome.name.lower()
            assert caught.value.details["http_status"] == 202
    assert copied == xml


def test_response_statuses_are_string_enums(monkeypatch):
    body = json.dumps({"validationResults": {
        "status": "PASS", "infoMessages": [{"type": "INFO", "status": "PASS", "code": "I"}],
        "warningMessages": [{"type": "WARN", "status": "WARN", "code": "W"}], "errorMessages": [],
    }, "reportingStatus": "REPORTED", "clearanceStatus": "CLEARED"})
    with gateway(monkeypatch, 200, body), report() as response:
        assert response.reporting_status is ReportingStatus.REPORTED
        assert response.clearance_status is ClearanceStatus.CLEARED
        results = response.validation_results
        assert results.status is ValidationStatus.PASS
        info, warning = results.info_messages[0], results.warning_messages[0]
        assert (info.message_type, info.status) == (MessageType.INFO, ValidationStatus.PASS)
        # 0.5 returned plain strings: comparisons, formatting and JSON are unchanged.
        assert response.reporting_status == "REPORTED" and f"{response.reporting_status}" == "REPORTED"
        assert str(results.status) == "PASS" and json.dumps(results.status) == '"PASS"'
        # Unrecognised values are kept verbatim, like core's Other(String).
        for value in (warning.message_type, warning.status):
            assert value == "WARN" and value.value == "WARN" and value.name == "OTHER"
            assert {"WARN": 1}[value] == 1
        assert isinstance(warning.message_type, MessageType)
        assert isinstance(warning.status, ValidationStatus)
    body = json.dumps({"validationResults": {}})
    with gateway(monkeypatch, 200, body), report() as response:
        assert response.reporting_status is None and response.clearance_status is None
        assert response.validation_results.status is None


@pytest.mark.parametrize("mode,header", [(ClearanceMode.DISABLED, "0"), (ClearanceMode.ENABLED, "1")])
def test_clearance_mode_sets_the_header(monkeypatch, mode, header):
    seen = {}
    body = '{"validationResults":{"status":"PASS"},"reportingStatus":"REPORTED"}'
    with gateway(monkeypatch, 200, body, headers=seen), report(clearance_options={"clearance": mode}):
        pass
    assert seen["clearance-status"] == header


@pytest.mark.parametrize("value", [None, "", "%%%", "/w==", "AA=="])
def test_cleared_invoice_missing_and_invalid(monkeypatch, value):
    body = json.dumps({"validationResults": {}, "reportingStatus": "REPORTED", "clearedInvoice": value})
    with gateway(monkeypatch, 200, body), report() as response:
        if value is None:
            assert response.cleared_invoice_base64 is None
            assert response.cleared_invoice_xml is None
        else:
            assert response.cleared_invoice_base64 == value
            with pytest.raises(ParseError) as caught:
                response.cleared_invoice_xml
            assert caught.value.details["http_status"] == 200
            assert caught.value.details["type"] == "api_cleared_invoice"


def test_response_children_remain_owned_after_parents_close(monkeypatch):
    from fatoora import _native
    from fatoora.errors import InvalidInputError

    body = json.dumps({"validationResults": {
        "status": "PASS", "infoMessages": {"code": "INFO", "message": "retained"},
        "warningMessages": [{"code": "WARN"}], "errorMessages": []
    }, "reportingStatus": "REPORTED"})
    with gateway(monkeypatch, 200, body):
        response = report()
    results = response.validation_results
    response.close()
    with pytest.raises(InvalidInputError):
        response.http_status
    assert results.status == "PASS"
    messages = results.info_messages
    assert len(messages) == 1
    assert results.warning_messages[0].code == "WARN"
    assert results.error_messages == []
    for method, index in [("info_message", 1), ("warning_message", 1), ("error_message", 0)]:
        with pytest.raises(Exception) as caught:
            getattr(results._handle, method)(index)
        error = caught.value.args[0]
        assert isinstance(error, _native.BindingError)
        assert error.code() == 1
    results.close()
    assert messages[0].code == "INFO"
    assert messages[0].message == "retained"
    messages[0].close()


def test_api_example_checks_acceptance_against_local_gateway(monkeypatch):
    import runpy
    body = '{"validationResults":{"status":"PASS"},"reportingStatus":"REPORTED"}'
    example = Path(__file__).resolve().parents[1] / "examples/api.py"
    with gateway(monkeypatch, 200, body):
        monkeypatch.setattr(fatoora, "ZatcaClient", partial(ZatcaClient, endpoint=Gateway.endpoint))
        namespace = runpy.run_path(str(example), run_name="__main__")
        namespace["response"].close()
        namespace["client"].close()
        namespace["pcsid"].close()
        namespace["signed"].close()


def test_http_releases_gil_and_retains_locked_arguments():
    # A subprocess bounds failures even if a regression holds the GIL forever.
    import subprocess
    import sys
    import textwrap

    fixture = Path(__file__).resolve().parents[3] / "fatoora-core/tests/fixtures/invoices/sample-simplified-invoice.xml"
    script = textwrap.dedent(r'''
        import base64
        import json
        from pathlib import Path
        import sys
        from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
        from threading import Event, Thread
        from fatoora import ClearanceMode, ProductionCsid, ZatcaClient, SignedInvoice
        from fatoora.config import Config, Environment
        from fatoora.errors import InvalidInputError

        received, release = Event(), Event()
        captured, failures, responses = {}, [], []

        class Handler(BaseHTTPRequestHandler):
            def do_POST(self):
                captured["body"] = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
                captured["authorization"] = self.headers["Authorization"]
                received.set()
                if not release.wait(8):
                    failures.append("request was never released")
                payload = b'{"validationResults":{"status":"PASS"},"reportingStatus":"REPORTED"}'
                self.send_response(200)
                self.send_header("Content-Length", str(len(payload)))
                self.end_headers()
                self.wfile.write(payload)
            def log_message(self, *args):
                pass

        server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        server_thread = Thread(target=server.serve_forever, daemon=True)
        server_thread.start()
        xml = Path(sys.argv[1]).read_text()
        invoice = SignedInvoice.from_xml(xml)
        credentials = ProductionCsid(Environment.NON_PRODUCTION, token="test-token", secret="test-secret")
        client = ZatcaClient(Config(Environment.NON_PRODUCTION), endpoint=f"http://127.0.0.1:{server.server_port}")
        def request():
            try:
                responses.append(client.report_simplified_invoice(invoice, credentials, clearance=ClearanceMode.DISABLED, accept_language="en"))
            except BaseException as exc:
                failures.append(repr(exc))
        request_thread = Thread(target=request, daemon=True)
        request_thread.start()
        mutation_threads = []
        try:
            assert received.wait(5), "HTTP operation blocked Python gateway: GIL was not released"
            for owner, action in [(invoice, "close"), (credentials, "close"), (client, "close")]:
                started, finished = Event(), Event()
                def mutate(owner=owner, action=action, started=started, finished=finished):
                    started.set()
                    try:
                        getattr(owner, action)()
                    except BaseException as exc:
                        failures.append(repr(exc))
                    finally:
                        finished.set()
                thread = Thread(target=mutate, daemon=True)
                mutation_threads.append(thread)
                thread.start()
                assert started.wait(2), "mutation thread was not scheduled"
                assert not finished.wait(0.15), f"{action} invalidated an argument during HTTP"
            release.set()
            request_thread.join(5)
            assert not request_thread.is_alive(), "HTTP request did not finish"
            for thread in mutation_threads:
                thread.join(3)
                assert not thread.is_alive(), "argument lock was not released"
            assert not failures, failures
            assert len(responses) == 1
            responses[0].ensure_accepted()
            assert responses[0].http_status == 200
            responses[0].close()
            assert base64.b64decode(captured["body"]["invoice"]).decode() == xml
            assert captured["authorization"] == "Basic " + base64.b64encode(b"test-token:test-secret").decode()
            for owner, name in ((invoice, "xml"), (credentials, "secret")):
                try:
                    getattr(owner, name)
                except InvalidInputError:
                    pass
                else:
                    raise AssertionError("closed object remained usable")
        finally:
            release.set()
            request_thread.join(2)
            for thread in mutation_threads:
                thread.join(2)
            server.shutdown()
            server.server_close()
            server_thread.join(2)
    ''')
    result = subprocess.run(
        [sys.executable, "-c", script, str(fixture)],
        capture_output=True, text=True, timeout=25,
    )
    assert result.returncode == 0, result.stdout + result.stderr


def test_timeout_raises_network_error(monkeypatch):
    body = json.dumps({"validationResults": {"status": "PASS"}, "reportingStatus": "REPORTED"})
    with gateway(monkeypatch, 200, body, delay=1.0):
        started = time.monotonic()
        with pytest.raises(NetworkError):
            report(timeout=0.1)
        assert time.monotonic() - started < 0.9


def test_generous_timeout_still_succeeds(monkeypatch):
    body = json.dumps({"validationResults": {"status": "PASS"}, "reportingStatus": "REPORTED"})
    with gateway(monkeypatch, 200, body), report(timeout=timedelta(seconds=30)) as response:
        assert response.outcome == InvoiceOutcome.ACCEPTED


@contextmanager
def raw_gateway(monkeypatch, *parts):
    """A gateway that writes ``parts`` as they are, then closes the connection."""
    class Handler(BaseHTTPRequestHandler):
        def do_POST(self):
            self.rfile.read(int(self.headers["Content-Length"]))
            try:
                for part in parts:
                    self.wfile.write(part)
            except ConnectionError:
                pass  # The client stopped reading.
            self.close_connection = True
        do_PATCH = do_POST
        def log_message(self, *args):
            pass
    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    thread = Thread(target=server.serve_forever, daemon=True)
    thread.start()
    monkeypatch.setattr(Gateway, "endpoint", f"http://127.0.0.1:{server.server_port}")
    try:
        yield
    finally:
        server.shutdown()
        server.server_close()
        thread.join()


CHUNK = b"400\r\n" + b"x" * 1024 + b"\r\n"
OVERSIZED = {
    "announced": (b"HTTP/1.1 200 OK\r\nContent-Length: 5000\r\n\r\n",),
    "chunked": (b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n", *[CHUNK] * 1000),
    "unannounced": (b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n", *[b"x" * 1024] * 1000),
}


@pytest.mark.parametrize("kind", OVERSIZED)
def test_oversized_response_is_a_network_error(monkeypatch, kind):
    with raw_gateway(monkeypatch, *OVERSIZED[kind]), pytest.raises(NetworkError) as caught:
        report(max_response_bytes=2000)
    assert caught.value.details == {"type": "api_response_too_large", "http_status": 200, "limit": 2000,
                                    "transient": False, "unsent": False, "resend_to_confirm": True}


def test_retired_endpoint_variable_is_an_error(monkeypatch):
    # The library reads the environment of the process, so give it a process of its own.
    import subprocess
    import sys
    script = """if True:
        from fatoora import Config, Environment, InvalidInputError, ZatcaClient
        config = Config(Environment.PRODUCTION)
        try:
            ZatcaClient(config)
        except InvalidInputError as error:
            assert error.details == {"type": "client_config", "reason": "endpoint_variable", "transient": False, "unsent": True,
                                     "resend_to_confirm": False}
        else:
            raise AssertionError("the variable was ignored or followed")
        ZatcaClient(config, endpoint="https://gateway.example").close()
    """
    monkeypatch.setenv("FATOORA_ZATCA_BASE_URL", "http://127.0.0.1:9")
    subprocess.run([sys.executable, "-c", script], check=True, timeout=60)


def test_proxy_receives_the_request(monkeypatch):
    body = '{"validationResults":{"status":"PASS"},"reportingStatus":"REPORTED"}'
    with gateway(monkeypatch, 200, body):
        proxy = Gateway.endpoint
        monkeypatch.setattr(Gateway, "endpoint", "http://gateway.invalid")
        report(proxy=proxy).close()
        with pytest.raises(NetworkError):
            report(proxy=False)
