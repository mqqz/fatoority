"""Exceptions raised by the fatoora bindings.

Every library failure raises a :class:`FatooraError` subclass chosen by its
:class:`ErrorKind`; an error code this version does not recognize raises the
base :class:`FatooraError` with ``kind`` set to ``None``.
"""

from __future__ import annotations

from datetime import timedelta
from enum import IntEnum
from functools import partial
from typing import TYPE_CHECKING, Any, ClassVar

if TYPE_CHECKING:
    from .api import InvoiceOutcome, IssuanceReport, ZatcaFinding


class ErrorKind(IntEnum):
    """Category of a library failure; each value is the stable numeric error code."""

    INVALID_INPUT = 1
    VALIDATION = 2
    PARSE = 3
    XML = 4
    CRYPTO = 5
    IO = 6
    NETWORK = 7
    UNAUTHORIZED = 8
    INTERNAL = 9
    API = 10


def _kind(code: int | None) -> ErrorKind | None:
    try:
        return ErrorKind(code)
    except ValueError:
        return None


class FatooraError(RuntimeError):
    """Base class of every error the fatoora bindings raise for a library failure.

    ``code`` is the numeric error code, ``kind`` its :class:`ErrorKind` (or
    ``None`` for a code this version does not recognize) and ``details`` the
    structured details as a ``dict``. A subclass constructed directly takes its
    own code.
    """

    _default_kind: ClassVar[ErrorKind | None] = None

    code: int | None
    kind: ErrorKind | None
    details: dict[str, Any]

    def __init__(self, message: str, *, code: int | None = None, details: dict[str, Any] | None = None) -> None:
        super().__init__(message)
        if code is None and self._default_kind is not None:
            code = int(self._default_kind)
        self.code = code
        self.kind = _kind(code)
        self.details = details if details is not None else {}

    @property
    def message(self) -> str:
        """The human-readable message; do not parse it."""
        return str(self.args[0]) if self.args else ""

    @property
    def http_status(self) -> int | None:
        """The HTTP status of the response, or ``None`` when none arrived."""
        return self.details.get("http_status")

    @property
    def is_transient(self) -> bool:
        """Whether the same request may succeed later without a change: a failed or broken
        connection, a timeout, HTTP 429 or HTTP 5xx.

        It does not say what happened to this request. Unless :attr:`is_unsent` is true,
        ZATCA may already have accepted the invoice, so send the same signed XML again. A
        copy that you sign again has the same hash, but it is not the document that ZATCA
        may have.

        It is false if a request with an OTP, for first credentials or a renewal, got no
        complete answer (the details type ``api_credentials_response_lost``). ZATCA takes an
        OTP once, so get a new one.
        """
        return self.details.get("transient") is True

    @property
    def is_unsent(self) -> bool:
        """Whether the request certainly never left: it could not be prepared, or no
        connection was made. An error that is not from a request, such as one from loading
        an invoice, is ``False``.

        ``False`` does not mean that ZATCA received it. If :attr:`http_status` is ``None``
        too, nobody knows.
        """
        return self.details.get("unsent") is True

    @property
    def should_resend_to_confirm(self) -> bool:
        """Whether ZATCA may have the invoice of this request, and sending the same signed XML
        again is the way to find out: no answer arrived, it was HTTP 429 or 5xx, or it was
        successful but broke off, is too large, cannot be read, or does not clearly say what
        ZATCA decided. If it is too large, raise ``max_response_bytes`` first.

        ``False`` does not mean that the outcome is known, or that there is nothing to send. A
        request that is :attr:`is_unsent` has nothing to confirm: send it later if it
        :attr:`is_transient`. A standard invoice that was reported with HTTP 409 may be reported
        already, but sending it again does not settle that.

        Only ask about the error of a report or a clearance. ZATCA only recognises a duplicate
        for 24 hours. The library never sends anything again on its own.
        """
        return self.details.get("resend_to_confirm") is True

    @property
    def outcome(self) -> InvoiceOutcome | None:
        """What ZATCA decided about the invoice, if this error is an answer of ZATCA that
        could be read: the same value as ``ValidationResponse.outcome``.

        A rejection with HTTP 400 is an error with the outcome ``REJECTED``, and one with HTTP
        200 is a response with that outcome, so ask both in the same way. ``UNKNOWN`` means
        that ZATCA answered and did not clearly say what it decided.

        ``None`` means that there is no answer to read: nothing arrived, it broke off, or it
        had another error status than 400, whatever its body says. See :attr:`should_resend_to_confirm`
        and :attr:`is_transient` then.
        """
        from .api import InvoiceOutcome

        name = self.details.get("outcome")
        return InvoiceOutcome[name.upper()] if isinstance(name, str) and name.upper() in InvoiceOutcome.__members__ else None

    @property
    def retry_after(self) -> timedelta | None:
        """How long the server asked to wait, from the ``Retry-After`` header, or ``None``."""
        seconds = self.details.get("retry_after_seconds")
        return None if seconds is None else timedelta(seconds=seconds)

    @staticmethod
    def from_code(code: int | None, message: str, details: dict[str, Any] | None = None) -> FatooraError:
        """Create the subclass that matches ``code``; ``FatooraError`` for an unknown code."""
        kind = _kind(code)
        cls = _CLASSES[kind] if kind is not None else FatooraError
        if cls is ParseError and (details or {}).get("type") == "api_cleared_invoice":
            cls = ClearedInvoiceError
        elif cls is ApiError and (details or {}).get("type") == "api_clearance_disabled":
            cls = ClearanceDisabledError
        return cls(message, code=code, details=details)


class InvalidInputError(FatooraError, ValueError):
    """A caller-supplied value is malformed, out of range or does not fit the client (code 1)."""

    _default_kind = ErrorKind.INVALID_INPUT


class ValidationError(FatooraError):
    """Input is well-formed but fails invoice, CSR or schema rules (code 2)."""

    _default_kind = ErrorKind.VALIDATION


class IssuanceValidationError(ValidationError):
    """A signed invoice did not pass ``SignedInvoice.validate_for_issuance`` (code 2).

    ``findings`` has every finding, errors and warnings: those of the profile report, then
    those of the checks that it does not cover. ``report`` is the report of the whole run, with
    the outcome ``IssuanceOutcome.REJECTED``. Store that one: its ``profile_report`` alone can
    be valid, if only the counter or the certificate is wrong.
    """

    findings: tuple[ZatcaFinding, ...]
    report: IssuanceReport

    def __init__(self, message: str, *, findings: tuple[ZatcaFinding, ...], report: IssuanceReport,
                 code: int | None = None, details: dict[str, Any] | None = None) -> None:
        super().__init__(message, code=code, details=details)
        self.findings = findings
        self.report = report

    def __reduce__(self) -> tuple[Any, ...]:
        # Pickling an exception passes only the message to the constructor.
        return partial(type(self), findings=self.findings, report=self.report), self.args, self.__dict__


class ParseError(FatooraError):
    """Structured input, such as an API response body, could not be parsed (code 3)."""

    _default_kind = ErrorKind.PARSE


class ClearedInvoiceError(ParseError):
    """The cleared invoice in a response is missing, unreadable or not the submitted one, or
    its signature could not be verified (code 3).

    It does not mean that ZATCA rejected the invoice, so do not issue the invoice again.
    ``ClearedInvoice.verify_signature`` sends nothing, so its error has no ``http_status``.
    """

    @property
    def reason(self) -> str:
        """What is wrong, such as ``"missing"`` or ``"invoice_hash_mismatch"``. New reasons can appear."""
        return self.details.get("reason", "")

    @property
    def field(self) -> str | None:
        """The field that differs, such as ``"seller"``, if ``reason`` is ``"field_mismatch"``."""
        return self.details.get("field")


class XmlError(FatooraError):
    """XML could not be serialized, parsed or processed (code 4)."""

    _default_kind = ErrorKind.XML


class CryptoError(FatooraError):
    """Key handling, signing, hashing or certificate processing failed (code 5)."""

    _default_kind = ErrorKind.CRYPTO


class IoError(FatooraError, OSError):
    """A file or other I/O operation failed (code 6)."""

    _default_kind = ErrorKind.IO


class NetworkError(FatooraError):
    """The HTTP request or response transport failed (code 7)."""

    _default_kind = ErrorKind.NETWORK


class UnauthorizedError(FatooraError):
    """The ZATCA API rejected the supplied credentials (code 8)."""

    _default_kind = ErrorKind.UNAUTHORIZED


class InternalError(FatooraError):
    """An internal invariant error (code 9)."""

    _default_kind = ErrorKind.INTERNAL


class ApiError(FatooraError):
    """The ZATCA API returned an error or non-accepted response (code 10)."""

    _default_kind = ErrorKind.API


class ClearanceDisabledError(ApiError):
    """ZATCA answered a clearance request with HTTP 303 and its message that clearance is
    disabled (code 10).

    The invoice is neither cleared nor reported. Pass the same signed invoice to
    ``ZatcaClient.report_standard_invoice``; the client never does that on its own. Any other
    HTTP 303 is a plain ``ApiError``. Only the English message is recognised, so do not ask for
    Arabic messages when you clear.
    """


_CLASSES: dict[ErrorKind, type[FatooraError]] = {
    cls._default_kind: cls  # type: ignore[misc]
    for cls in (
        InvalidInputError,
        ValidationError,
        ParseError,
        XmlError,
        CryptoError,
        IoError,
        NetworkError,
        UnauthorizedError,
        InternalError,
        ApiError,
    )
}

__all__ = [
    "ApiError",
    "ClearanceDisabledError",
    "ClearedInvoiceError",
    "CryptoError",
    "ErrorKind",
    "FatooraError",
    "InternalError",
    "InvalidInputError",
    "IoError",
    "IssuanceValidationError",
    "NetworkError",
    "ParseError",
    "UnauthorizedError",
    "ValidationError",
    "XmlError",
]
