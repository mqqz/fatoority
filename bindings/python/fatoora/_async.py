"""``AsyncZatcaClient``: the ZATCA gateway client for ``asyncio``, sending through httpx.

The native library prepares each request and decodes each response, exactly as
for the blocking :class:`~fatoora.ZatcaClient`; only the HTTP exchange runs in
Python. httpx is an optional dependency (``pip install "fatoority[async]"``),
imported when a client is created.
"""
from __future__ import annotations

import asyncio
from datetime import timedelta
import json
from typing import TYPE_CHECKING, Any, Literal, Optional, Union

from . import _native
from .api import (ComplianceCsid, Config, Csr, HttpResponse, PreparedRequest, ProductionCsid,
                  RenewalOutcome, SignedInvoice, ValidationResponse, ZatcaClient, _call, _PreparedRequest,
                  _RequestPreparation)
from .errors import InvalidInputError, NetworkError

if TYPE_CHECKING:
    import httpx

_INSTALL_HINT = 'AsyncZatcaClient requires httpx; install it with: pip install "fatoority[async]"'


def _import_httpx():
    try:
        import httpx
    except ImportError as exc:
        raise ImportError(_INSTALL_HINT, name="httpx") from exc
    return httpx


def _network_error(message: str, cause: BaseException, *, transient: bool = True, unsent: bool = False) -> NetworkError:
    # The shape of the core's transport errors (details type "network"). Unless it is unsent,
    # nobody knows whether ZATCA has the request.
    return NetworkError(f"{message}: {cause}" if str(cause) else message,
                        details={"type": "network", "transient": transient, "unsent": unsent,
                                 "resend_to_confirm": not unsent,
                                 "diagnostics": [{"message": str(cause) or message}]})


def _lost_credentials(message: str, cause: BaseException) -> NetworkError:
    # The core's ``ZatcaError::CredentialsResponseLost``: ZATCA takes an OTP once, so a request
    # that has one cannot be sent again.
    return NetworkError(f"{message}: {cause}" if str(cause) else message,
                        details={"type": "api_credentials_response_lost", "http_status": None,
                                 "message": str(cause) or message, "transient": False, "unsent": False,
                                 "resend_to_confirm": False})


def _read_error(status: int, cause: BaseException) -> NetworkError:
    # The core's ``ZatcaError::ResponseRead``: headers arrived, the body did not. Decoding the
    # response adds ``resend_to_confirm``, which depends on the status.
    text = str(cause) or type(cause).__name__
    return NetworkError(f"Failed to read ZATCA response (HTTP {status}): {text}",
                        details={"type": "api_response_read", "http_status": status, "transient": True, "unsent": False,
                                 "message": text})


class _TooLarge(Exception):
    pass


class AsyncZatcaClient(_RequestPreparation):
    """Asynchronous ZATCA gateway client for ``asyncio``.

    It has the methods of :class:`~fatoora.ZatcaClient`, as coroutines, and
    returns the same objects and raises the same errors. The native library
    builds and decodes each request; httpx sends it, without following
    redirects.

    ``timeout``, ``connect_timeout``, ``max_response_bytes``, ``endpoint``,
    ``proxy`` and ``disable_sandbox_clearance`` are the settings of :class:`~fatoora.ZatcaClient`, with the same defaults.

    Pass ``http_client`` to send through your own ``httpx.AsyncClient`` (to
    share its connection pool, proxies or TLS settings). Its own timeouts also
    apply. ``connect_timeout`` and ``proxy`` belong to that client, so setting one of
    them here as well raises ``ValueError``. Closing this client
    leaves it open. Without one, the client creates an ``httpx.AsyncClient`` and
    closes it in :meth:`aclose`. Use ``async with`` to close the client when done.

    Requires httpx: ``pip install "fatoority[async]"``.
    """

    def __init__(self, config: Config, *, timeout: Optional[Union[float, timedelta]] = None,
                 connect_timeout: Optional[Union[float, timedelta]] = None,
                 max_response_bytes: Optional[int] = None, endpoint: Optional[str] = None,
                 proxy: Union[str, Literal[False], None] = None,
                 disable_sandbox_clearance: bool = False,
                 http_client: Optional["httpx.AsyncClient"] = None) -> None:
        httpx = _import_httpx()
        if http_client is not None:
            if not isinstance(http_client, httpx.AsyncClient):
                raise TypeError("http_client must be an httpx.AsyncClient or None")
            for name, value in (("connect_timeout", connect_timeout), ("proxy", proxy)):
                if value is not None:
                    raise ValueError(f"set {name} on the http_client instead")
        self._httpx = httpx
        native = ZatcaClient(config, timeout=timeout, connect_timeout=connect_timeout,
                             max_response_bytes=max_response_bytes, endpoint=endpoint, proxy=proxy,
                             disable_sandbox_clearance=disable_sandbox_clearance)
        self._native: Optional[ZatcaClient] = native
        self._timeout: float = native._invoke("timeout_ms") / 1000
        self._limit: int = native._invoke("max_response_bytes")
        self._owns_http = http_client is None
        if http_client is None:
            # Like the native client: no ambient proxy for a plain-text endpoint. Without
            # trust_env httpx also ignores SSL_CERT_FILE, so the TLS context is made here.
            http_client = httpx.AsyncClient(
                timeout=httpx.Timeout(None, connect=native._invoke("connect_timeout_ms") / 1000),
                follow_redirects=False, proxy=proxy or None, verify=httpx.create_ssl_context(),
                trust_env=proxy is None and not (endpoint or "").lower().startswith("http:"))
        self._http: "httpx.AsyncClient" = http_client

    async def __aenter__(self) -> "AsyncZatcaClient":
        self._client()
        return self

    async def __aexit__(self, *args: Any) -> None:
        await self.aclose()

    async def aclose(self) -> None:
        """Close the client, and the ``httpx.AsyncClient`` it created (not one passed in)."""
        native, self._native = self._native, None
        if native is None:
            return
        native.close()
        if self._owns_http:
            await self._http.aclose()

    def __repr__(self) -> str:
        if self._native is None:
            return "<AsyncZatcaClient closed>"
        return f"AsyncZatcaClient(timeout={self._timeout!r})"

    def _client(self) -> ZatcaClient:
        if self._native is None:
            raise InvalidInputError("object is closed", details={"type": "binding_error", "unsent": True})
        return self._native

    def _prepare(self, method: str, *args):
        return self._client()._invoke(method, *args)

    async def request_compliance_csid(self, csr: Csr, otp: str) -> ComplianceCsid:
        """Exchange a CSR and OTP for compliance CSID credentials."""
        request = self.prepare_request_compliance_csid(csr, otp)
        return request.decode_response(await self.send(request))

    async def request_production_csid(self, ccsid: ComplianceCsid) -> ProductionCsid:
        """Exchange compliance credentials for production CSID credentials."""
        request = self.prepare_request_production_csid(ccsid)
        return request.decode_response(await self.send(request))

    async def renew_csid(self, pcsid: ProductionCsid, csr: Csr, otp: str,
                         accept_language: Optional[str] = None) -> RenewalOutcome:
        """Renew production credentials with a new CSR and OTP. ZATCA normally returns
        ``ComplianceRequired``: the new certificate must pass the compliance checks first.

        ``accept_language`` is the language of ZATCA's messages: ``en``, the default, or ``ar``,
        with or without a region. Another value raises ``InvalidInputError``.
        """
        request = self.prepare_renew_csid(pcsid, csr, otp, accept_language)
        return request.decode_response(await self.send(request))

    async def check_invoice_compliance(self, invoice: SignedInvoice, ccsid: ComplianceCsid) -> ValidationResponse:
        request = self.prepare_check_invoice_compliance(invoice, ccsid)
        return request.decode_response(await self.send(request))

    async def report_simplified_invoice(self, invoice: SignedInvoice, pcsid: ProductionCsid, *,
                                        accept_language: Optional[str] = None) -> ValidationResponse:
        """Report a simplified invoice.

        ``accept_language`` is the language of ZATCA's messages: ``en``, the default, or ``ar``,
        with or without a region. Another value raises ``InvalidInputError``.
        """
        request = self.prepare_report_simplified_invoice(
            invoice, pcsid, accept_language=accept_language)
        return request.decode_response(await self.send(request))

    async def clear_standard_invoice(self, invoice: SignedInvoice, pcsid: ProductionCsid, *,
                                     accept_language: Optional[str] = None) -> ValidationResponse:
        """Clear a standard invoice.

        Raises ``ClearanceDisabledError`` if ZATCA says that clearance is disabled. Then pass
        the same invoice to ``report_standard_invoice``. Only the English message is
        recognised, so leave ``accept_language`` unset, or ``en``.
        """
        request = self.prepare_clear_standard_invoice(
            invoice, pcsid, accept_language=accept_language)
        return request.decode_response(await self.send(request))

    async def report_standard_invoice(self, invoice: SignedInvoice, pcsid: ProductionCsid, *,
                                      accept_language: Optional[str] = None) -> ValidationResponse:
        """Report a standard invoice, credit note or debit note while ZATCA has disabled
        clearance. The response has no cleared invoice.

        Use it only after the clearance of this invoice raised ``ClearanceDisabledError``, and
        pass the same signed invoice. HTTP 409 raises ``ApiError`` here: ZATCA describes it as a
        duplicate only for simplified invoices. The invoice may already be reported, so read
        the message.

        ``accept_language`` is the language of ZATCA's messages: ``en``, the default, or ``ar``,
        with or without a region. Another value raises ``InvalidInputError``.
        """
        request = self.prepare_report_standard_invoice(invoice, pcsid, accept_language=accept_language)
        return request.decode_response(await self.send(request))

    async def send(self, request: PreparedRequest) -> HttpResponse:
        """Send a prepared request once and return the response as it arrived, whatever its
        status is.

        Store it, then pass it to ``decode_response`` of the request. The other methods do
        both in one step. Raises ``NetworkError`` if no response arrived. Unless its
        ``is_unsent`` is true, ZATCA may have received the request. With your own
        ``http_client``, ``is_unsent`` is not true for a failed connection, because that
        client may have tried more than once.
        """
        if not isinstance(request, _PreparedRequest):
            raise TypeError("request must come from one of the prepare_ methods")
        _call(lambda client, prepared: client.ensure_endpoint(prepared.endpoint()), self._client(), request)
        httpx = self._httpx
        http = self._http
        # Read the native request completely before awaiting. Like the native client,
        # it asks for no compression, whatever an injected client does by default.
        built = http.build_request(request.method, request.url,
                                   headers=[*request.headers, ("Accept-Encoding", "identity")],
                                   content=request.body)
        status: Optional[int] = None
        headers = "[]"
        body = bytearray()

        async def exchange() -> None:
            nonlocal status, headers
            response = await http.send(built, stream=True, follow_redirects=False)
            try:
                # Latin-1, as in the native client.
                headers = json.dumps([[name.decode("latin-1").lower(), value.decode("latin-1")]
                                      for name, value in response.headers.raw])
                status = response.status_code
                length = response.headers.get("content-length", "")
                if length.isdecimal() and int(length) > self._limit:
                    raise _TooLarge
                # Unlike aiter_bytes, aiter_raw does not decompress, which could
                # allocate far more than the limit before a chunk is checked. An event
                # hook or a mock transport may have read the whole body already.
                chunks = response.aiter_bytes if response.is_stream_consumed else response.aiter_raw
                async for chunk in chunks():
                    if len(chunk) > self._limit - len(body):
                        raise _TooLarge
                    body.extend(chunk)
            finally:
                await response.aclose()

        def received(make=_native.HttpResponse.received, *args: Any) -> HttpResponse:
            return HttpResponse._wrap(_call(make, status, headers, bytes(body), *args))

        try:
            await asyncio.wait_for(exchange(), self._timeout)
        except _TooLarge:
            return received(_native.HttpResponse.too_large, self._limit)
        except (httpx.InvalidURL, httpx.UnsupportedProtocol) as exc:
            # Never sent: resending the same request fails the same way.
            raise _network_error("ZATCA request failed", exc, transient=False, unsent=True) from exc
        except (httpx.HTTPError, OSError, asyncio.TimeoutError) as exc:
            if status is not None:
                response = received(_native.HttpResponse.interrupted, "")
                response._failure = _read_error(status, exc)
                response._failure.__cause__ = exc
                return response
            # Another client can have tried before, so only this one's says that nothing was sent.
            unsent = self._owns_http and isinstance(exc, (httpx.ConnectError, httpx.ConnectTimeout))
            timed_out = isinstance(exc, (httpx.TimeoutException, asyncio.TimeoutError))
            message = "ZATCA request timed out" if timed_out else "ZATCA request failed"
            if not unsent and any(name.lower() == "otp" for name, _ in request.headers):
                raise _lost_credentials(message, exc) from exc
            raise _network_error(message, exc, unsent=unsent) from exc
        return received()
