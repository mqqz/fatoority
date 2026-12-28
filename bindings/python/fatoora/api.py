from __future__ import annotations

from collections.abc import Iterable
from contextlib import ExitStack
import dataclasses
from dataclasses import dataclass, field
from datetime import date, datetime, timedelta, timezone
from decimal import Decimal
from enum import Enum, IntEnum, IntFlag
import json
import math
import os
import re
from threading import RLock
from typing import Any, Callable, Literal, Optional, Protocol, Union
import uuid as _uuid
import warnings

from . import _native
from .errors import FatooraError, InvalidInputError, IssuanceValidationError, NetworkError

class Environment(IntEnum):
    NON_PRODUCTION = 0
    SIMULATION = 1
    PRODUCTION = 2

class InvoiceOutcome(IntEnum):
    """Outcome of the invoked operation; compliance acceptance only means the check passed.

    ``DUPLICATE`` means ZATCA already accepted an invoice with the same hash
    (HTTP 208 from clearance, HTTP 409 from reporting a simplified invoice). Treat it as accepted
    and stop resending.
    """
    UNKNOWN = 0
    ACCEPTED = 1
    REJECTED = 2
    DUPLICATE = 3

class InvoiceOperation(IntEnum):
    """The kind of invoice request a response answers, which decides how to read it."""
    REPORTING = 0
    CLEARANCE = 1
    COMPLIANCE = 2
    #: Reporting of a standard invoice while ZATCA has disabled clearance. HTTP 409 is an error.
    STANDARD_REPORTING = 3


class _WireStatus(str, Enum):
    """A ZATCA response status; the value is the text ZATCA sent.

    Members are ``str`` subclasses, so ``status == "REPORTED"``, ``str(status)``,
    f-strings and ``json.dumps`` behave as they do for plain strings.
    A value this version does not recognise is preserved verbatim, like the
    core's ``Other(String)`` variant: it comes back as a member named
    ``"OTHER"`` whose ``value`` (and string form) is the text ZATCA sent.
    """

    def __str__(self) -> str:
        return str.__str__(self)

    def __format__(self, spec: str) -> str:
        return str.__format__(self, spec)

    def __hash__(self) -> int:
        return str.__hash__(self)

    @classmethod
    def _missing_(cls, value):
        if not isinstance(value, str):
            return None
        member = str.__new__(cls, value)
        member._name_ = "OTHER"
        member._value_ = value
        return member


class ReportingStatus(_WireStatus):
    """``reportingStatus`` of a reporting response."""
    REPORTED = "REPORTED"
    NOT_REPORTED = "NOT_REPORTED"


class ClearanceStatus(_WireStatus):
    """``clearanceStatus`` of a clearance response."""
    CLEARED = "CLEARED"
    NOT_CLEARED = "NOT_CLEARED"


class ValidationStatus(_WireStatus):
    """Overall ``validationResults.status``, or the ``status`` of one validation message."""
    PASS = "PASS"
    WARNING = "WARNING"
    ERROR = "ERROR"


class MessageType(_WireStatus):
    """The ``type`` of a validation message."""
    INFO = "INFO"
    WARNING = "WARNING"
    ERROR = "ERROR"


# COMPAT(1.0): callers of 0.8 use the members that call the next three functions; remove the
# functions, these members and the argument vat_category= of InvoiceBuilder.
def _renamed(old: str, new: str) -> None:
    """Warn the caller of a member that is kept under its former name."""
    warnings.warn(f"{old} is renamed to {new}", DeprecationWarning, stacklevel=3)


def _party_identifier(old: str) -> None:
    """Warn the caller of a setter that adds an identifier to a party after it is set."""
    warnings.warn(f"{old}() is deprecated: pass the identifiers with the party, "
                  "Party(..., identifiers=(...))", DeprecationWarning, stacklevel=3)


def _invoice_category(what: str) -> None:
    """Warn the caller of a setter for the VAT category that an invoice does not have."""
    warnings.warn(f"{what} has no effect: every line has its own VAT category",
                  DeprecationWarning, stacklevel=3)


def _wire_status(cls, text: Optional[str]):
    return None if text is None else cls(text)


class InvoiceTypeKind(IntEnum):
    TAX = 0
    PREPAYMENT = 1
    CREDIT_NOTE = 2
    DEBIT_NOTE = 3

class InvoiceSubType(IntEnum):
    STANDARD = 0
    SIMPLIFIED = 1

class VatCategory(IntEnum):
    EXEMPT = 0
    STANDARD = 1
    ZERO = 2
    OUT_OF_SCOPE = 3

class InvoiceFlag(IntFlag):
    THIRD_PARTY = 1
    NOMINAL = 2
    EXPORT = 4
    SUMMARY = 8
    SELF_BILLED = 16

@dataclass(frozen=True)
class TaxExemption:
    reason_code: Optional[str] = None
    reason: Optional[str] = None

    def _native_value(self):
        return _call(_native.TaxExemption.new, self.reason_code, self.reason)

    @classmethod
    def _from_native(cls, value):
        return cls(_call(value.reason_code), _call(value.reason))

@dataclass(frozen=True)
class VatBreakdown:
    category: VatCategory
    rate: Decimal
    taxable_amount: Decimal
    tax_amount: Decimal
    exemption: TaxExemption
    omitted_rate: bool = False

    def _native_value(self):
        value = _call(_native.VatBreakdown.new, int(self.category), _decimal(self.rate), _decimal(self.taxable_amount), _decimal(self.tax_amount), self.exemption._native_value())
        return _call(value.omit_vat_rate) if self.omitted_rate else value

@dataclass(frozen=True)
class InvoiceTotals:
    tax_inclusive: Decimal
    tax_amount: Decimal
    line_extension: Decimal
    allowance_total: Decimal
    charge_total: Decimal
    taxable_amount: Decimal
    prepaid_amount: Decimal
    payable_rounding_amount: Decimal
    payable_amount: Decimal


_StrPath = Union[str, "os.PathLike[str]"]
_DecimalIn = Union[Decimal, str, int]
_UuidIn = Union[_uuid.UUID, str]
_DateIn = Union[date, str]
_DateTimeIn = Union[datetime, str]


def _repr_value(value):
    if isinstance(value, Enum):
        return f"{type(value).__name__}.{value.name}"
    return repr(value)


class _Owned:
    """Own a generated object; serialize calls that could consume its state."""
    # Property names shown by ``repr``; ``_repr_redacted`` names are never read.
    _repr_fields: tuple[str, ...] = ()
    _repr_redacted: tuple[str, ...] = ()

    # How to obtain an instance of a type without a public constructor.
    _factories: str = ""

    def __init__(self, *args, **kwargs):
        name = type(self).__name__
        raise TypeError(f"{name} has no public constructor; use {self._factories or 'the methods that return it'}")

    def _attach(self, handle) -> None:
        self._handle = handle
        self._lock = RLock()

    @classmethod
    def _wrap(cls, handle):
        """Wrap a native handle without running a public ``__init__``."""
        obj = cls.__new__(cls)
        _Owned._attach(obj, handle)
        return obj

    def close(self):
        with self._lock:
            self._handle = None

    def __enter__(self):
        with self._lock:
            self._require_open()
        return self

    def __exit__(self, *args):
        self.close()

    def _require_open(self, **details):
        if self._handle is None:
            raise InvalidInputError("object is closed", details={"type": "binding_error", **details})
        return self._handle

    def _invoke(self, name, *args):
        return _call(lambda owner, *values: getattr(owner, name)(*values), self, *args)

    def _invoke_optional(self, name):
        # A fallible optional string crosses the FFI as an `x_present`/`x` pair.
        def read(owner):
            return getattr(owner, name)() if getattr(owner, f"{name}_present")() else None

        return _call(read, self)

    def __repr__(self) -> str:
        name = type(self).__name__
        try:
            if getattr(self, "_handle", None) is None:
                return f"<{name} closed>"
            parts = [f"{field}={_repr_value(getattr(self, field))}" for field in self._repr_fields]
            parts += [f"{field}='<redacted>'" for field in self._repr_redacted]
            return f"{name}({', '.join(parts)})"
        except Exception:
            return f"<{name} object at {id(self):#x}>"


def _call(function, *args):
    # Hold all argument owners through GIL-releasing calls. Stable ordering avoids
    # deadlocks when two callers use the same objects in a different order.
    owners = sorted({id(v): v for v in args if isinstance(v, _Owned)}.values(), key=id)
    with ExitStack() as locks:
        for owner in owners:
            locks.enter_context(owner._lock)
        # A client only prepares and sends requests, so with one nothing has been sent yet.
        details = {"unsent": True} if any(isinstance(v, ZatcaClient) for v in args) else {}
        values = [v._require_open(**details) if isinstance(v, _Owned) else v for v in args]
        try:
            value = function(*values)
        except Exception as exc:
            if len(exc.args) != 1 or not isinstance(exc.args[0], _native.BindingError):
                raise
            raise _library_error(exc.args[0]) from None
        return _convert(value)


def _library_error(error) -> FatooraError:
    message, details = error.message(), json.loads(error.details_json())
    report = error.issuance_report()
    if report is None:
        return FatooraError.from_code(error.code(), message, details)
    findings = tuple(_finding_value(error.issuance_finding(i)) for i in range(error.issuance_findings_len()))
    return IssuanceValidationError(message, findings=findings, report=IssuanceReport._from_native(report), details=details)


def _native_enum_member(value):
    # nanobind wraps each generated enum in a class holding a nested Python
    # enum of the same name; compare against it to recover the member.
    for member in getattr(type(value), type(value).__name__):
        if value == member:
            return member
    raise ValueError(f"unexpected native enum value: {value!r}")


def _native_enum_value(value) -> int:
    return _native_enum_member(value).value


def _native_enum_wire(value) -> str:
    # ``PreviousInvoiceHash`` -> ``previous_invoice_hash``: the JSON wire name.
    return re.sub(r"(?<!^)(?=[A-Z])", "_", _native_enum_member(value).name).lower()


def _convert(value):
    public = _NATIVE_ENUMS.get(type(value))
    if public is not None:
        return public(_native_enum_value(value))
    if isinstance(value, _native.Bytes):
        return value._copy()
    if isinstance(value, _native.BytesList):
        return [_call(value.get, i) for i in range(value.len())]
    return value


# Generated enums share discriminants with the public IntEnums; the others
# surface as plain ints for internal mapping.
_NATIVE_ENUMS = {
    _native.Environment: Environment,
    _native.InvoiceOutcome: InvoiceOutcome,
    _native.InvoiceTypeKind: InvoiceTypeKind,
    _native.InvoiceSubType: InvoiceSubType,
    _native.VatCategory: VatCategory,
    _native.AdjustmentKind: int,
}
_CHARGE = 1  # _native.AdjustmentKind.Charge


def _flag(value: bool, name: str) -> int:
    # Booleans map onto two-variant native enums (AdjustmentKind) whose
    # discriminant 1 is the "true" case.
    if not isinstance(value, bool):
        raise TypeError(f"{name} must be a bool")
    return int(value)


def _decimal(value: _DecimalIn) -> str:
    if isinstance(value, (float, bool)) or not isinstance(value, (Decimal, str, int)):
        raise TypeError("decimal values must be Decimal, str, or int")
    return format(value, "f") if isinstance(value, Decimal) else str(value)

def _optional_decimal(value):
    return None if value is None else Decimal(value)


def _to_decimal(value: _DecimalIn, name: str) -> Decimal:
    """Validate a decimal input (``Decimal``, ``str`` or ``int``) and return it as ``Decimal``."""
    try:
        text = _decimal(value)
    except TypeError:
        raise TypeError(f"{name} must be a Decimal, str or int") from None
    try:
        result = Decimal(text)
    except ArithmeticError:
        result = None
    if result is None or not result.is_finite():
        raise ValueError(f"{name} is not a decimal number: {text!r}")
    return result


def _to_optional_decimal(value: Optional[_DecimalIn], name: str) -> Optional[Decimal]:
    return None if value is None else _to_decimal(value, name)


def _check_text(value, name: str, optional: bool = False) -> None:
    if value is None and optional:
        return
    if not isinstance(value, str):
        raise TypeError(f"{name} must be a str" + (" or None" if optional else ""))


def _frozen(cls, **values):
    """Build a frozen dataclass from trusted native data, skipping ``__post_init__``."""
    obj = object.__new__(cls)
    for name, value in values.items():
        object.__setattr__(obj, name, value)
    return obj


def _set(obj, **values) -> None:
    """Normalize fields of a frozen dataclass from ``__post_init__``."""
    for name, value in values.items():
        object.__setattr__(obj, name, value)


# --- dates, times and UUIDs ---------------------------------------------------------

def _uuid_text(value: Optional[_UuidIn], name: str = "uuid") -> Optional[str]:
    if value is None or isinstance(value, str):
        return value
    if isinstance(value, _uuid.UUID):
        return str(value)
    raise TypeError(f"{name} must be a uuid.UUID or str")


def _date_text(value: Optional[_DateIn], name: str) -> Optional[str]:
    if value is None or isinstance(value, str):
        return value
    if isinstance(value, datetime):
        raise TypeError(f"{name} must be a datetime.date, not a datetime; use .date()")
    if isinstance(value, date):
        return value.isoformat()
    raise TypeError(f"{name} must be a datetime.date or str")


_RIYADH = timezone(timedelta(hours=3))


def _timestamp_text(value: Optional[_DateTimeIn], name: str) -> Optional[str]:
    """Aware ``datetime`` -> Riyadh time as ``YYYY-MM-DDTHH:MM:SS``."""
    if value is None or isinstance(value, str):
        return value
    if not isinstance(value, datetime):
        raise TypeError(f"{name} must be a timezone-aware datetime or str")
    if value.tzinfo is None or value.utcoffset() is None:
        raise ValueError(f"{name} must be timezone-aware (for example tzinfo=timezone.utc)")
    return value.astimezone(_RIYADH).strftime("%Y-%m-%dT%H:%M:%S")


def _parse_date(text: Optional[str]) -> Optional[date]:
    return None if text is None else date.fromisoformat(text)


def _parse_timestamp(text: Optional[str]) -> Optional[datetime]:
    """Parse RFC 3339 text; a missing offset means UTC (ZATCA timestamps are UTC)."""
    if text is None:
        return None
    value = text[:-1] + "+00:00" if text.endswith(("Z", "z")) else text
    # Core may report nanoseconds; Python 3.10 only parses 3 or 6 fraction
    # digits, and ``datetime`` holds microseconds anyway.
    value = re.sub(r"\.(\d+)", lambda m: "." + m.group(1)[:6].ljust(6, "0"), value, count=1)
    parsed = datetime.fromisoformat(value)
    return parsed if parsed.tzinfo is not None else parsed.replace(tzinfo=timezone.utc)


class Config(_Owned):
    _repr_fields = ('env',)

    def __init__(self, env: Environment = Environment.NON_PRODUCTION):
        self._attach(_call(_native.Config.new, int(env)))

    @property
    def env(self) -> Environment:
        return Environment(self._invoke("env"))

class Certificate(_Owned):
    """One X.509 certificate, such as a ZATCA CSID."""
    _repr_fields = ('subject', 'not_after')
    _factories = "Certificate.from_pem(pem) or Certificate.from_der(der)"

    @classmethod
    def from_pem(cls, pem: str) -> 'Certificate':
        return cls._wrap(_call(_native.Certificate.from_pem, pem))

    @classmethod
    def from_der(cls, der: bytes) -> 'Certificate':
        return cls._wrap(_call(_native.Certificate.from_der, der))

    @classmethod
    def from_binary_security_token(cls, token: str) -> 'Certificate':
        """Read the certificate in a stored ``binary_security_token``, which ZATCA encodes
        in Base64 twice. Any other form is an ``InvalidInputError``. With credentials, use
        their ``certificate``."""
        return cls._wrap(_call(_native.Certificate.from_binary_security_token, token))

    def to_pem(self) -> str:
        return self._invoke("to_pem")

    def to_der(self) -> bytes:
        return self._invoke("to_der")

    @property
    def subject(self) -> str:
        """Subject distinguished name (RFC 4514)."""
        return self._invoke("subject")

    @property
    def issuer(self) -> str:
        """Issuer distinguished name (RFC 4514)."""
        return self._invoke("issuer")

    @property
    def serial_number(self) -> str:
        """Serial number in decimal."""
        return self._invoke("serial_number")

    @property
    def not_before(self) -> datetime:
        """Start of the validity period (aware, UTC)."""
        return _parse_timestamp(self._invoke("not_before"))

    @property
    def not_after(self) -> datetime:
        """End of the validity period, inclusive (aware, UTC)."""
        return _parse_timestamp(self._invoke("not_after"))

    @property
    def vat_number(self) -> Optional[str]:
        """VAT registration number from the SAN directory name ``UID``."""
        return self._invoke("vat_number")

    @property
    def invoice_types(self) -> Optional[str]:
        """Invoice-type flags from the SAN directory name ``title``, such as ``"1100"``."""
        return self._invoke("invoice_types")

    @property
    def permits_standard_invoices(self) -> bool:
        return self._invoke("permits_standard_invoices")

    @property
    def permits_simplified_invoices(self) -> bool:
        return self._invoke("permits_simplified_invoices")

    @property
    def public_key(self) -> 'PublicKey':
        """The public key. Raises ``InvalidInputError`` when it is not a secp256k1 key."""
        return PublicKey._wrap(self._invoke("public_key"))

    @property
    def public_key_spki_der(self) -> bytes:
        """The DER ``SubjectPublicKeyInfo`` of the key, whatever kind of key it is.

        Two certificates have the same key when these bytes are equal. ``public_key`` only
        reads a secp256k1 key; the certificate on a cleared invoice can have another kind.
        """
        return self._invoke("public_key_spki_der")


class PublicKey(_Owned):
    """A secp256k1 public key, from a certificate or for building a CSR for a key held in
    an HSM or KMS. Objects with the same key are equal, also after ``close``."""
    _factories = "PublicKey.from_spki_der(der), PublicKey.from_spki_pem(pem) or PublicKey.from_sec1(point)"
    # The SEC1 point, kept when first compared or when closed, so equality and hash never change.
    _point: Optional[bytes] = None

    @classmethod
    def from_spki_der(cls, der: bytes) -> 'PublicKey':
        """DER ``SubjectPublicKeyInfo``, as returned by AWS KMS ``GetPublicKey``."""
        return cls._wrap(_call(_native.PublicKey.from_spki_der, der))

    @classmethod
    def from_spki_pem(cls, pem: str) -> 'PublicKey':
        """PEM ``SubjectPublicKeyInfo`` (``BEGIN PUBLIC KEY``)."""
        return cls._wrap(_call(_native.PublicKey.from_spki_pem, pem))

    @classmethod
    def from_sec1(cls, point: bytes) -> 'PublicKey':
        """SEC1 point: uncompressed (65 bytes) or compressed (33 bytes)."""
        return cls._wrap(_call(_native.PublicKey.from_sec1, point))

    def to_spki_der(self) -> bytes:
        """DER ``SubjectPublicKeyInfo``."""
        return self._invoke("to_spki_der")

    def to_spki_pem(self) -> str:
        """PEM ``SubjectPublicKeyInfo`` (``BEGIN PUBLIC KEY``)."""
        return self._invoke("to_spki_pem")

    def to_sec1(self) -> bytes:
        """Uncompressed SEC1 point: the byte 4, then X and Y (65 bytes)."""
        return self._invoke("to_sec1")

    def close(self):
        with self._lock:
            self._identity()
            super().close()

    def _identity(self) -> bytes:
        with self._lock:
            if self._point is None:
                self._point = self.to_sec1()
            return self._point

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, PublicKey):
            return NotImplemented
        return self is other or self._identity() == other._identity()

    def __hash__(self) -> int:
        return hash(self._identity())


class _PendingSignature(_Owned):
    """Sign ``prehash`` as-is with ECDSA secp256k1, then call ``finish_der`` or ``finish_raw``.

    ``prehash`` is the exact 32 bytes ECDSA signs: do not hash it again. Finishing
    verifies the signature and consumes the object, even when it fails.
    """
    _factories = "the begin_signing functions"

    @property
    def prehash(self) -> bytes:
        return self._invoke("prehash_bytes")

    def _finish(self, method: str, signature: bytes):
        return self._invoke(method, signature)


class PendingInvoiceSignature(_PendingSignature):
    def finish_der(self, signature: bytes) -> 'SignedInvoice':
        """Finish with a DER ECDSA signature (AWS KMS, Google Cloud KMS)."""
        return SignedInvoice._wrap(self._finish("finish_der", signature))

    def finish_raw(self, signature: bytes) -> 'SignedInvoice':
        """Finish with a raw 64-byte ``r || s`` signature (PKCS#11, Azure Key Vault)."""
        return SignedInvoice._wrap(self._finish("finish_raw", signature))


class PendingXmlSignature(_PendingSignature):
    def finish_der(self, signature: bytes) -> str:
        """Finish with a DER ECDSA signature and return the signed XML."""
        return self._finish("finish_der", signature)

    def finish_raw(self, signature: bytes) -> str:
        """Finish with a raw 64-byte ``r || s`` signature and return the signed XML."""
        return self._finish("finish_raw", signature)


class PendingCsrSignature(_PendingSignature):
    def finish_der(self, signature: bytes) -> 'Csr':
        """Finish with a DER ECDSA signature."""
        return Csr._wrap(self._finish("finish_der", signature))

    def finish_raw(self, signature: bytes) -> 'Csr':
        """Finish with a raw 64-byte ``r || s`` signature."""
        return Csr._wrap(self._finish("finish_raw", signature))


class InvoiceSigner(_Owned):
    """Signs invoices with a certificate and its private key.

    Every constructor rejects a key that does not match the certificate. Signing
    rejects a certificate outside its validity period.
    """

    def __init__(self, certificate: Certificate, key: 'SigningKey') -> None:
        self._attach(_call(_native.InvoiceSigner.new, certificate, key))

    def sign_xml(self, xml: str) -> str:
        return self._invoke("sign_xml", xml)

    def sign_xml_at(self, xml: str, signing_time: _DateTimeIn) -> str:
        """``sign_xml`` at a time that you give instead of the time of the system clock.

        For an application that decides with another clock, such as its database, and for
        tests. ``signing_time`` is an aware ``datetime`` or RFC 3339 text. The certificate
        must be valid then, and it is the signing time in the invoice, which states it in
        UTC and whole seconds.
        """
        return self._invoke("sign_xml_at", xml, _signing_time_text(signing_time))

    @classmethod
    def from_pem(cls, cert_pem: str, key_pem: str) -> 'InvoiceSigner':
        return cls._wrap(_call(_native.InvoiceSigner.from_pem, cert_pem, key_pem))

    @classmethod
    def from_der(cls, cert_der: bytes, key_der: bytes) -> 'InvoiceSigner':
        return cls._wrap(_call(_native.InvoiceSigner.from_der, cert_der, key_der))

    @property
    def certificate(self) -> Certificate:
        return Certificate._wrap(self._invoke("certificate"))

class SigningKey(_Owned):
    _factories = "SigningKey.generate(), SigningKey.from_pem(pem) or SigningKey.from_der(der)"

    @classmethod
    def from_pem(cls, pem: str) -> 'SigningKey':
        return cls._wrap(_call(_native.SigningKey.from_pem, pem))

    @classmethod
    def from_der(cls, der: bytes) -> 'SigningKey':
        return cls._wrap(_call(_native.SigningKey.from_der, der))

    @classmethod
    def generate(cls) -> 'SigningKey':
        return cls._wrap(_call(_native.SigningKey.generate))

    def to_pem(self) -> str:
        return self._invoke("to_pem")

    def to_der(self) -> bytes:
        return self._invoke("to_der")

    @property
    def public_key(self) -> PublicKey:
        """The public key of this private key. It is not secret.

        Compare it with ``Csr.public_key`` or ``Certificate.public_key`` to see that a key
        that you saved belongs to a request or to a certificate."""
        return PublicKey._wrap(self._invoke("public_key"))

class CsrProperties(_Owned):
    """The subject and extension fields of a ZATCA CSR (all keyword-only)."""

    def __init__(self, *, common_name: str, serial_number: str, organization_identifier: str,
                 organization_unit_name: str, organization_name: str, country_name: str,
                 invoice_type: str, location_address: str, industry_business_category: str) -> None:
        self._attach(_call(_native.CsrProperties.new, common_name, serial_number, organization_identifier,
                           organization_unit_name, organization_name, country_name, invoice_type,
                           location_address, industry_business_category))

    @classmethod
    def from_str(cls, properties: str) -> 'CsrProperties':
        """Parse CSR properties text (the ZATCA ``csr.*=`` properties format)."""
        return cls._wrap(_call(_native.CsrProperties.from_str, properties))

    @classmethod
    def from_file(cls, path: _StrPath) -> 'CsrProperties':
        """Read and parse a CSR properties file."""
        return cls._wrap(_call(_native.CsrProperties.from_file, os.fspath(path)))

    def build(self, key: SigningKey, env: Environment) -> 'Csr':
        return Csr._wrap(self._invoke("build", key, int(env)))

    def begin_signing(self, public_key: PublicKey, env: Environment) -> PendingCsrSignature:
        """Prepare a CSR for a key held by an external signer (HSM, KMS, ...)."""
        return PendingCsrSignature._wrap(self._invoke("begin_signing", public_key, int(env)))

class Csr(_Owned):
    _repr_fields = ('subject_string',)
    _factories = "CsrProperties.build(key, env), Csr.from_pem(pem) or Csr.from_der(der)"

    @classmethod
    def from_der(cls, der: bytes) -> 'Csr':
        return cls._wrap(_call(_native.Csr.from_der, der))

    @classmethod
    def from_pem(cls, pem: str) -> 'Csr':
        """Read a certificate request from PEM text (``BEGIN CERTIFICATE REQUEST``)."""
        return cls._wrap(_call(_native.Csr.from_pem, pem))

    def to_base64(self) -> str:
        return self._invoke("to_base64")

    def to_pem_base64(self) -> str:
        return self._invoke("to_pem_base64")

    def to_der(self) -> bytes:
        return self._invoke("to_der")

    def to_pem(self) -> str:
        return self._invoke("to_pem")

    @property
    def subject_string(self) -> str:
        return self._invoke("subject_string")

    @property
    def extension_values_der(self) -> list[bytes]:
        return self._invoke("extension_values_der")

    @property
    def public_key(self) -> PublicKey:
        """The public key that the request asks a certificate for.

        Compare it with ``SigningKey.public_key`` before you send a request that you saved:
        a one-time password is used up by the request. Raises ``InvalidInputError`` when it
        is not a secp256k1 key."""
        return PublicKey._wrap(self._invoke("public_key"))

    def verify(self) -> None:
        """Check that the request is signed by the private key of its public key.

        ``from_pem`` and ``from_der`` do not check this. Raises ``InvalidInputError`` (the
        details type ``csr_signature``) if the request was changed, cut or signed with
        another key. It does not check the fields."""
        self._invoke("verify")

def _member(kind, value) -> int:
    """The number of a ``kind`` member. An ``IntEnum`` equals any other with the same number,
    so reject a member of another one instead of reading it as this one."""
    if isinstance(value, Enum) and not isinstance(value, kind):
        raise TypeError(f"expected {kind.__name__}, got {value!s}")
    return int(kind(value))


class _Csid(_Owned):
    _repr_fields = ('request_id', 'env')
    _repr_redacted = ('binary_security_token', 'secret')
    _native_type: Any = None

    def __init__(self, env: Environment, *, token: str, secret: str, request_id: Optional[str] = None) -> None:
        """Credentials from stored values: the ``binary_security_token`` and ``secret``
        ZATCA issued, and its optional request ID."""
        self._attach(_call(self._native_type.new, int(env), request_id, token, secret))

    @property
    def request_id(self) -> Optional[str]:
        """The ZATCA request ID, or ``None`` when the credentials have none."""
        return self._invoke("request_id")

    @property
    def env(self) -> Environment:
        return Environment(self._invoke("env"))

    @property
    def binary_security_token(self) -> str:
        return self._invoke("binary_security_token")

    @property
    def secret(self) -> str:
        return self._invoke("secret")

    @property
    def certificate(self) -> Certificate:
        """The certificate in ``binary_security_token``, to sign invoices with or to check its
        expiry. Raises ``InvalidInputError`` when the token does not hold one."""
        return Certificate._wrap(self._invoke("certificate"))

class ComplianceCsid(_Csid):
    """Compliance CSID credentials, returned by ``ZatcaClient.request_compliance_csid``
    and, for most renewals, in ``ComplianceRequired``."""
    _native_type = _native.ComplianceCsid

    @classmethod
    def decode_response(cls, env: Environment, status: int, body: bytes) -> "ComplianceCsid":
        """Decode the response to a compliance credential request from its HTTP status and
        body, for example one stored before a restart.

        ``env`` is the environment the request went to: the response does not say it.
        The body has the token and secret, so protect it like the credentials.
        """
        return cls._wrap(_call(cls._native_type.decode_response, _member(Environment, env), status, body))

class ProductionCsid(_Csid):
    """Production CSID credentials, returned by ``ZatcaClient.request_production_csid``."""
    _native_type = _native.ProductionCsid

    @classmethod
    def decode_response(cls, env: Environment, status: int, body: bytes) -> "ProductionCsid":
        """Decode the response to a first production credential request from its HTTP status and
        body, for example one stored before a restart. Decode a renewal with
        ``decode_renewal_response`` instead.

        ``env`` is the environment the request went to: the response does not say it.
        The body has the token and secret, so protect it like the credentials.
        """
        return cls._wrap(_call(cls._native_type.decode_response, _member(Environment, env), status, body))

@dataclass(frozen=True)
class ComplianceRequired:
    """A renewal whose new certificate must pass the compliance checks first.

    Send sample invoices with ``credentials``, then exchange them through
    ``ZatcaClient.request_production_csid``. They cannot report or clear invoices.
    """
    credentials: ComplianceCsid


@dataclass(frozen=True)
class Renewed:
    """A complete renewal: ``credentials`` are the new production credentials."""
    credentials: ProductionCsid


#: What ZATCA returned for ``ZatcaClient.renew_csid``. Match on it, and keep the
#: current production credentials until you have the new ones.
RenewalOutcome = Union[ComplianceRequired, Renewed]


def _renewal_outcome(native) -> RenewalOutcome:
    compliance = _call(native.compliance_csid)
    if compliance is not None:
        return ComplianceRequired(ComplianceCsid._wrap(compliance))
    return Renewed(ProductionCsid._wrap(_call(native.production_csid)))


def decode_renewal_response(env: Environment, status: int, body: bytes) -> RenewalOutcome:
    """Decode the response to a renewal from its HTTP status and body, for example one
    stored before a restart.

    ``env`` is the environment the request went to: the response does not say it.
    The body has the token and secret, so protect it like the credentials.
    """
    return _renewal_outcome(_call(_native.RenewalOutcome.decode_response, _member(Environment, env), status, body))


class ValidationMessage(_Owned):
    _repr_fields = ('message_type', 'code', 'status')
    _factories = "ValidationResults.info_messages, warning_messages or error_messages"

    @property
    def message_type(self) -> Optional[MessageType]:
        return _wire_status(MessageType, self._invoke("message_type_raw"))

    @property
    def code(self) -> Optional[str]:
        return self._invoke("code")

    @property
    def category(self) -> Optional[str]:
        return self._invoke("category")

    @property
    def message(self) -> Optional[str]:
        return self._invoke("message")

    @property
    def status(self) -> Optional[ValidationStatus]:
        return _wire_status(ValidationStatus, self._invoke("status_raw"))

class ValidationResults(_Owned):
    _repr_fields = ('status',)
    _factories = "ValidationResponse.validation_results"

    @property
    def status(self) -> Optional[ValidationStatus]:
        return _wire_status(ValidationStatus, self._invoke("status_raw"))

    @property
    def info_messages(self) -> list[ValidationMessage]:
        return [ValidationMessage._wrap(self._invoke("info_message", i)) for i in range(self._invoke("info_len"))]

    @property
    def warning_messages(self) -> list[ValidationMessage]:
        return [ValidationMessage._wrap(self._invoke("warning_message", i)) for i in range(self._invoke("warning_len"))]

    @property
    def error_messages(self) -> list[ValidationMessage]:
        return [ValidationMessage._wrap(self._invoke("error_message", i)) for i in range(self._invoke("error_len"))]

class ClearedInvoice(_Owned):
    """The invoice that ZATCA returned for a clearance request, matched with the submitted one.

    It has the same content, with a new signature and QR code. Give the buyer ``xml``, not
    the XML you submitted. Matching does not check the new signature, and nothing here
    proves that the invoice comes from ZATCA.
    """
    _repr_fields = ('uuid', 'invoice_hash')
    _factories = "ValidationResponse.match_cleared_invoice"

    @property
    def xml(self) -> str:
        """The exact XML that ZATCA returned. Store it without changes."""
        return self._invoke("xml")

    @property
    def uuid(self) -> str:
        """The UUID, the same as in the submitted invoice."""
        return self._invoke("uuid")

    @property
    def invoice_hash(self) -> str:
        """The invoice hash of the returned XML, the same as of the submitted invoice."""
        return self._invoke("invoice_hash")

    @property
    def qr_code(self) -> str:
        """The QR code to print on the invoice, in Base64."""
        return self._invoke("qr_code")

    def verify_signature(self) -> None:
        """Verify the new signature with the certificate inside the XML.

        Success does not mean that the certificate is from ZATCA: its issuer, expiry and
        revocation are not checked. Raises ``ClearedInvoiceError`` if the signature is wrong
        (``invalid_signature``) or of a kind that cannot be checked
        (``unsupported_signature``). This always fails for an invoice from the developer
        sandbox, whose sample certificate does not belong to the signature.
        """
        self._invoke("verify_signature")

    @property
    def signer_certificate(self) -> "Certificate":
        """The certificate that is next to the new signature in the XML, to record who signed
        or to notice that the key changed.

        It is read and not checked: ``verify_signature`` says whether its key made the
        signature, and nothing says that it is ZATCA's. Compare ``public_key_spki_der`` of
        the certificates: the simulation signs with a P-256 key, for which ``public_key``
        raises. Raises ``ClearedInvoiceError`` (``unsupported_signature``) if the XML does
        not have exactly one certificate that can be read.
        """
        return Certificate._wrap(self._invoke("signer_certificate"))


class ValidationResponse(_Owned):
    _repr_fields = ('http_status', 'outcome')
    _factories = "decode_response or the ZatcaClient methods that return it"

    @classmethod
    def decode_response(cls, operation: InvoiceOperation, status: int, body: bytes) -> "ValidationResponse":
        """Decode the response to ``operation`` from its HTTP status and body, for
        example one stored before a restart.

        The result is the same as from the client. A status or operation inside the
        body is ignored. The body has to be complete: for one that broke off, use
        ``decode_http_response``.
        """
        return cls._wrap(_call(_native.ValidationResponse.decode_response, _member(InvoiceOperation, operation), status, body))

    @classmethod
    def decode_http_response(cls, operation: InvoiceOperation, response: "HttpResponse") -> "ValidationResponse":
        """Decode the response to ``operation``, also if its body is not complete, by the
        same rules as the prepared request::

            response = HttpResponse(status, {}, body, is_complete=is_complete)
            result = ValidationResponse.decode_http_response(operation, response)

        An incomplete response is never accepted and never a duplicate. Raises
        ``NetworkError`` if the body matters and is not complete. For other statuses, such as
        HTTP 503, the error is that of the status.
        """
        operation = _member(InvoiceOperation, operation)
        return cls._wrap(response._decode_with(
            lambda: _call(_native.ValidationResponse.decode_http_response, operation, response)))

    @property
    def http_status(self) -> Optional[int]:
        return self._invoke("http_status")

    @property
    def outcome(self) -> InvoiceOutcome:
        return self._invoke("outcome")

    @property
    def should_resend_to_confirm(self) -> bool:
        """Whether ZATCA may have the reported or cleared invoice, and sending the same signed
        XML again is the way to find out: the ``outcome`` is unknown.

        If the second answer is the same, look into it yourself. ZATCA only recognises a
        duplicate for 24 hours. It is ``False`` for a compliance check, which neither reports nor
        clears the invoice. The library never sends anything again on its own. For a request
        without a response, see ``FatooraError.should_resend_to_confirm``.
        """
        return self._invoke("should_resend_to_confirm")

    def ensure_accepted(self) -> None:
        return self._invoke("ensure_accepted")

    def match_cleared_invoice(self, submitted: "SignedInvoice") -> Optional[ClearedInvoice]:
        """Get the cleared invoice, after checking that ZATCA accepted it and that it is the
        ``submitted`` one.

        ``None`` means that ZATCA accepted the invoice and did not return it. Look for the
        cleared invoice in an earlier response, and do not give the buyer the XML that you
        submitted.

        The invoice must have the same UUID and invoice hash, a new signature, and a QR code
        that belongs to both. A duplicate works too.

        Raises ``ApiError`` unless ZATCA accepted the invoice. Any other error has the
        details type ``api_cleared_invoice``, and does not mean that ZATCA rejected the
        invoice.
        """
        cleared = self._invoke("match_cleared_invoice", submitted)
        return None if cleared is None else ClearedInvoice._wrap(cleared)

    @property
    def cleared_invoice_base64(self) -> Optional[str]:
        return self._invoke("cleared_invoice_base64")

    @property
    def cleared_invoice_xml(self) -> Optional[str]:
        return self._invoke_optional("cleared_invoice_xml")

    @property
    def reporting_status(self) -> Optional[ReportingStatus]:
        return _wire_status(ReportingStatus, self._invoke("reporting_status_raw"))

    @property
    def clearance_status(self) -> Optional[ClearanceStatus]:
        return _wire_status(ClearanceStatus, self._invoke("clearance_status_raw"))

    @property
    def qr_seller_status(self) -> Optional[str]:
        return self._invoke("qr_seller_status")

    @property
    def qr_buyer_status(self) -> Optional[str]:
        return self._invoke("qr_buyer_status")

    @property
    def validation_results(self) -> ValidationResults:
        return ValidationResults._wrap(self._invoke("validation_results"))

class _HasItems(Protocol):
    """The headers of an HTTP library. Not all of them are a ``Mapping``: ``http.client`` has a message."""

    def items(self) -> Iterable[tuple[str, str]]: ...


class HttpResponse(_Owned):
    """An HTTP response before it is decoded: as it arrived from ``ZatcaClient.send``, or your own.

    Store its ``status`` and ``body``, with the ``operation`` or ``env`` of the request, to
    decode it again later. If it is not complete, store ``is_complete`` and ``exceeded_limit``
    too. The body can have an invoice, or the token and secret of new credentials, so protect
    it and keep it out of your logs.
    """
    _repr_fields = ("status", "is_complete", "exceeded_limit")
    # The error for a body that broke off, from a client that sends through httpx.
    _failure: Optional[FatooraError] = None

    def __init__(self, status: int, headers: Union[_HasItems, Iterable[tuple[str, str]]], body: bytes,
                 *, is_complete: bool = True, exceeded_limit: Optional[int] = None):
        """A response that you received with your own HTTP client or stored, or for a test.

        Pass it to ``decode_response`` of the request, or to
        ``ValidationResponse.decode_http_response``. With its headers, an error has
        ``retry_after``, which ``decode(status, body)`` cannot know. ``headers`` has ``items()``,
        like the ``headers`` of most HTTP libraries, or is pairs of a name and a value.

        Pass ``is_complete=False`` if part of the body is missing, because the connection
        broke, for example. Pass ``exceeded_limit``, in bytes, if the body was not read to the
        end because it is larger: the ``exceeded_limit`` of a response that you stored. The
        response is not complete then.
        """
        pairs = headers.items() if hasattr(headers, "items") else headers
        encoded = json.dumps([[name, value] for name, value in pairs])
        if exceeded_limit is not None:
            if isinstance(exceeded_limit, bool) or not isinstance(exceeded_limit, int):
                raise TypeError("exceeded_limit must be an int or None")
            self._attach(_call(_native.HttpResponse.too_large, status, encoded, body, exceeded_limit))
        elif is_complete:
            self._attach(_call(_native.HttpResponse.received, status, encoded, body))
        else:
            self._attach(_call(_native.HttpResponse.interrupted, status, encoded, body, "the body is incomplete"))

    def _decode_with(self, decode: Callable[[], Any]) -> Any:
        try:
            return decode()
        except NetworkError as error:
            # The library's own error does not know what broke the connection. But only the
            # library knows what the status says about the invoice.
            if self._failure is not None:
                if error.details.get("type") == "api_credentials_response_lost":
                    # Nor that the request had an OTP, which cannot be sent again.
                    self._failure.details = {**error.details, "message": self._failure.details["message"]}
                else:
                    self._failure.details["resend_to_confirm"] = error.should_resend_to_confirm
                raise self._failure from self._failure.__cause__
            raise

    @property
    def status(self) -> int:
        """The HTTP status."""
        return self._invoke("status")

    @property
    def headers(self) -> list[tuple[str, str]]:
        """Every header as a name and value, in the order received. Names are in lower case."""
        return [(name, value) for name, value in json.loads(self._invoke("headers_json"))]

    def header(self, name: str) -> Optional[str]:
        """The first header with this name, in any case, or ``None``."""
        return self._invoke("header", name)

    @property
    def body(self) -> bytes:
        """The exact bytes of the body, or those that arrived if it is not complete."""
        return self._invoke("body")

    @property
    def is_complete(self) -> bool:
        """Whether the whole body was read.

        It is not if the connection broke, the request timed out or the body is larger than
        the limit. If you store an incomplete response, store this and ``exceeded_limit`` too.
        """
        return self._invoke("is_complete")

    @property
    def exceeded_limit(self) -> Optional[int]:
        """The limit in bytes, if the body was not read to the end because it is larger.

        ``None`` for a complete body and for one that broke off. The two give different
        errors: a body that broke off can be asked for again, and one above the limit comes
        again until you raise the limit. So store this with an incomplete response.
        """
        return self._invoke("exceeded_limit")

    @property
    def retry_after(self) -> Optional[timedelta]:
        """How long the server asks you to wait, from the ``Retry-After`` header, or
        ``None`` when it does not say."""
        seconds = self._invoke("retry_after_seconds")
        return None if seconds is None else timedelta(seconds=seconds)


class _PreparedRequest(_Owned):
    _repr_fields = ("method", "url")
    _repr_redacted = ("headers", "body")

    @staticmethod
    def _result(native) -> Any:
        raise NotImplementedError

    @property
    def method(self) -> str:
        return self._invoke("method")

    @property
    def url(self) -> str:
        return self._invoke("url")

    @property
    def headers(self) -> list[tuple[str, str]]:
        """The headers to send, as names and values. They contain credentials, so do not log them."""
        return [(name, value) for name, value in json.loads(self._invoke("headers_json"))]

    @property
    def body(self) -> bytes:
        return self._invoke("body")

    def _decode(self, status: int, body: bytes):
        return self._result(self._invoke("decode", status, body))

    def _decode_response(self, response: HttpResponse):
        return self._result(response._decode_with(lambda: self._invoke("decode_response", response)))


class _CredentialRequest(_PreparedRequest):
    @property
    def env(self) -> Environment:
        """The environment of this request. Store it with the response to decode that later."""
        return Environment(self._invoke("env"))


class InvoiceRequest(_PreparedRequest):
    """A prepared reporting, clearance or compliance request. It contains credentials."""
    _factories = "ZatcaClient.prepare_report_simplified_invoice and the similar methods"
    _result = staticmethod(ValidationResponse._wrap)

    @property
    def operation(self) -> InvoiceOperation:
        """The operation of this request. Store it with the response to decode that later
        with ``ValidationResponse.decode_response``."""
        return InvoiceOperation(_native_enum_value(self._invoke("operation")))

    def decode(self, status: int, body: bytes) -> ValidationResponse:
        """Decode a response that you received with your own HTTP client."""
        return self._decode(status, body)

    def decode_response(self, response: HttpResponse) -> ValidationResponse:
        """Decode a response from ``ZatcaClient.send``. A body that is not complete raises
        ``NetworkError``."""
        return self._decode_response(response)


class ComplianceRequest(_CredentialRequest):
    """A prepared request for compliance credentials. It contains the OTP."""
    _factories = "ZatcaClient.prepare_request_compliance_csid"
    _result = staticmethod(ComplianceCsid._wrap)

    def decode(self, status: int, body: bytes) -> ComplianceCsid:
        """Decode a response that you received with your own HTTP client."""
        return self._decode(status, body)

    def decode_response(self, response: HttpResponse) -> ComplianceCsid:
        """Decode a response from ``ZatcaClient.send``. A body that is not complete raises
        ``NetworkError``."""
        return self._decode_response(response)


class ProductionRequest(_CredentialRequest):
    """A prepared request for production credentials. It contains credentials."""
    _factories = "ZatcaClient.prepare_request_production_csid"
    _result = staticmethod(ProductionCsid._wrap)

    def decode(self, status: int, body: bytes) -> ProductionCsid:
        """Decode a response that you received with your own HTTP client."""
        return self._decode(status, body)

    def decode_response(self, response: HttpResponse) -> ProductionCsid:
        """Decode a response from ``ZatcaClient.send``. A body that is not complete raises
        ``NetworkError``."""
        return self._decode_response(response)


class RenewalRequest(_CredentialRequest):
    """A prepared renewal. It contains credentials and the OTP."""
    _factories = "ZatcaClient.prepare_renew_csid"
    _result = staticmethod(_renewal_outcome)

    def decode(self, status: int, body: bytes) -> RenewalOutcome:
        """Decode a response that you received with your own HTTP client."""
        return self._decode(status, body)

    def decode_response(self, response: HttpResponse) -> RenewalOutcome:
        """Decode a response from ``ZatcaClient.send``. A body that is not complete raises
        ``NetworkError``."""
        return self._decode_response(response)


#: A request from one of the ``prepare_`` methods, for ``ZatcaClient.send``.
PreparedRequest = Union[InvoiceRequest, ComplianceRequest, ProductionRequest, RenewalRequest]
_SEND = {InvoiceRequest: "invoice", ComplianceRequest: "compliance",
         ProductionRequest: "production", RenewalRequest: "renewal"}

# --- invoice value models -------------------------------------------------------------
#
# Frozen dataclasses for the data an invoice holds. Their constructors validate
# their input; values read from an invoice are built straight from native data.

@dataclass(frozen=True)
class Identifier:
    """An identifier and its optional scheme (``schemeID``), such as ``Identifier("7003339333", "CRN")``."""
    value: str
    scheme: Optional[str] = None

    def __post_init__(self) -> None:
        _check_text(self.value, "value")
        _check_text(self.scheme, "scheme", optional=True)

    @classmethod
    def _from_native(cls, native) -> "Identifier":
        return _frozen(cls, value=_call(native.value), scheme=_call(native.scheme))


def _identifier_in(value, name: str) -> Optional[Identifier]:
    """Accept an ``Identifier`` or a bare value string."""
    if value is None or isinstance(value, Identifier):
        return value
    if isinstance(value, str):
        return Identifier(value)
    raise TypeError(f"{name} must be an Identifier or str")


def _optional_identifier(native) -> Optional[Identifier]:
    return None if native is None else Identifier._from_native(native)


def _vat_breakdown_value(native) -> VatBreakdown:
    return VatBreakdown(VatCategory(_call(native.category)), Decimal(_call(native.rate)),
                        Decimal(_call(native.taxable_amount)), Decimal(_call(native.tax_amount)),
                        TaxExemption._from_native(_call(native.exemption)), not _call(native.has_vat_rate))


def _address_fields(native) -> dict[str, Any]:
    return {name: _call(getattr(native, name)) for name in (
        "country_code", "city", "street", "building_number", "postal_code",
        "additional_street", "additional_number", "district", "province")}


@dataclass(frozen=True)
class Address:
    """A postal address.

    The constructor checks the country code and normalizes it to its ISO 3166-1
    alpha-3 form (``"SA"`` becomes ``"SAU"``). Another part can be empty text if
    you do not have it.
    """
    country_code: str
    city: str
    street: str
    building_number: str
    postal_code: str
    additional_street: Optional[str] = None
    additional_number: Optional[str] = None
    district: Optional[str] = None
    province: Optional[str] = None

    def __post_init__(self) -> None:
        _set(self, **_address_fields(self._native_value()))

    def _native_value(self):
        native = _call(_native.Address.new, self.country_code, self.city, self.street,
                       self.building_number, self.postal_code, self.additional_street,
                       self.additional_number, self.district)
        return native if self.province is None else _call(native.with_province, self.province)

    @classmethod
    def _from_native(cls, native) -> "Address":
        return _frozen(cls, **_address_fields(native))

    def with_province(self, province: str) -> "Address":
        """Return a copy with ``province`` (the country subdivision) set."""
        return dataclasses.replace(self, province=province)

@dataclass(frozen=True)
class Party:
    """A seller or buyer.

    ``vat_id`` and the entries of ``identifiers`` accept an ``Identifier`` or a
    plain string. The first of ``identifiers`` is the party's main other
    identifier (``other_id``); the rest are additional identifiers.
    """
    name: str
    address: Optional[Address] = None
    vat_id: Optional[Identifier] = None
    identifiers: tuple[Identifier, ...] = ()

    def __post_init__(self) -> None:
        _check_text(self.name, "name")
        if self.address is not None and not isinstance(self.address, Address):
            raise TypeError("address must be an Address or None")
        if isinstance(self.identifiers, (str, Identifier)):
            raise TypeError("identifiers must be a sequence of Identifier")
        _set(self, vat_id=_identifier_in(self.vat_id, "vat_id"),
             identifiers=tuple(_identifier_in(v, "identifiers") for v in self.identifiers))

    @property
    def other_id(self) -> Optional[Identifier]:
        """The first identifier, or ``None``."""
        return self.identifiers[0] if self.identifiers else None

    @classmethod
    def _from_native(cls, native) -> "Party":
        address = _call(native.address)
        vat_id = _call(native.vat_id)
        return _frozen(
            cls, name=_call(native.name),
            address=None if address is None else Address._from_native(address),
            vat_id=None if vat_id is None else _frozen(Identifier, value=_call(vat_id.value), scheme=None),
            identifiers=tuple(Identifier._from_native(_call(native.identifier, i))
                              for i in range(_call(native.identifiers_len))))


@dataclass(frozen=True)
class InvoiceNote:
    """An invoice note; ``language_id`` is ``None`` when the note has no language."""
    text: str
    language_id: Optional[str] = None

    def __post_init__(self) -> None:
        _check_text(self.text, "text")
        _check_text(self.language_id, "language_id", optional=True)

    @property
    def language(self) -> str:
        """The note language, ``"en"`` when the note has none."""
        return "en" if self.language_id is None else self.language_id

    @classmethod
    def _from_native(cls, native) -> "InvoiceNote":
        return _frozen(cls, text=_call(native.text), language_id=_call(native.language_id))


def _reference_fields(native) -> dict[str, Any]:
    return {"id": _call(native.id), "uuid": _call(native.uuid),
            "issue_date": _parse_date(_call(native.issue_date)),
            "issue_time": _call(native.issue_time),
            "document_type_code": _call(native.document_type_code)}


@dataclass(frozen=True)
class OriginalInvoiceRef:
    """A reference to another document: the billing reference of a credit or
    debit note, or a line's document reference (a prepayment invoice).

    ``uuid`` accepts ``uuid.UUID`` or text and ``issue_date`` a ``datetime.date``
    or ``"YYYY-MM-DD"``; ``issue_time`` is ``HH:MM:SS`` (AST) or ``HH:MM:SSZ`` (UTC).
    """
    id: str
    uuid: Optional[str] = None
    issue_date: Optional[date] = None
    issue_time: Optional[str] = None
    document_type_code: Optional[str] = None

    def __post_init__(self) -> None:
        _set(self, **_reference_fields(self._native_value()))

    def _native_value(self):
        return _call(_native.OriginalInvoiceRef.new, self.id, _uuid_text(self.uuid),
                     _date_text(self.issue_date, "issue_date"), self.issue_time, self.document_type_code)

    @classmethod
    def _from_native(cls, native) -> "OriginalInvoiceRef":
        return _frozen(cls, **_reference_fields(native))

@dataclass(frozen=True)
class PaymentMeans:
    """A payment means: the UNTDID 4461 ``code`` (``"10"`` cash, ``"30"`` credit
    transfer, ...), instruction notes, and an optional payee account."""
    code: str
    instruction_notes: tuple[str, ...] = ()
    account_identifier: Optional[str] = None
    payment_terms: Optional[str] = None

    def __post_init__(self) -> None:
        if isinstance(self.instruction_notes, str):
            raise TypeError("instruction_notes must be a sequence of str, not a str")
        _set(self, instruction_notes=tuple(self.instruction_notes))
        for note in self.instruction_notes:
            _check_text(note, "instruction note")
        self._native_value()

    def _native_value(self):
        native = _call(_native.PaymentMeans.new, self.code, None)
        for note in self.instruction_notes:
            native = _call(native.with_instruction_note, note)
        if self.has_account():
            native = _call(native.with_account, self.account_identifier, self.payment_terms)
        return native

    @classmethod
    def _from_native(cls, native) -> "PaymentMeans":
        return _frozen(cls, code=_call(native.code),
                       instruction_notes=tuple(_call(native.instruction_note_at, i)
                                               for i in range(_call(native.instruction_notes_len))),
                       account_identifier=_call(native.account_identifier),
                       payment_terms=_call(native.payment_terms))

    @property
    def instruction_note(self) -> Optional[str]:
        """The first instruction note, or ``None``."""
        return self.instruction_notes[0] if self.instruction_notes else None

    def has_account(self) -> bool:
        """Whether a payee account identifier or payment terms are set."""
        return self.account_identifier is not None or self.payment_terms is not None

    def with_instruction_note(self, value: str) -> "PaymentMeans":
        """Return a copy with ``value`` appended to the instruction notes."""
        return dataclasses.replace(self, instruction_notes=self.instruction_notes + (value,))

    def with_account(self, id: Optional[str] = None, terms: Optional[str] = None) -> "PaymentMeans":
        """Return a copy with the payee account identifier and payment terms set."""
        return dataclasses.replace(self, account_identifier=id, payment_terms=terms)

@dataclass(frozen=True)
class Adjustment:
    """An allowance or charge, on the document or on a line.

    Give a fixed ``amount``, or use :meth:`percent_of` for a percentage of a
    base amount. ``reason``/``reason_code`` describe it. The other fields
    apply to document-level entries: ``charge`` (``False`` for an allowance),
    the VAT ``category`` and ``rate`` (or ``omitted_rate=True`` for an
    out-of-scope entry without a rate), the ``exemption`` and the number of
    identical ``cac:TaxCategory`` elements (``tax_category_count``).
    ``InvoiceBuilder.add_allowance``/``add_charge`` take the category and rate
    as arguments instead; values read from an invoice carry all fields (line
    adjustments report their line's category and rate).
    """
    amount: Decimal
    reason: Optional[str] = None
    reason_code: Optional[str] = None
    base_amount: Optional[Decimal] = None
    percentage: Optional[Decimal] = None
    charge: bool = False
    category: Optional[VatCategory] = None
    rate: Optional[Decimal] = None
    exemption: TaxExemption = TaxExemption()
    tax_category_count: int = 1
    omitted_rate: bool = False

    def __post_init__(self) -> None:
        if (self.base_amount is None) != (self.percentage is None):
            raise ValueError("base_amount and percentage must be given together")
        if not isinstance(self.charge, bool):
            raise TypeError("charge must be a bool")
        if not isinstance(self.omitted_rate, bool):
            raise TypeError("omitted_rate must be a bool")
        if isinstance(self.tax_category_count, bool) or not isinstance(self.tax_category_count, int):
            raise TypeError("tax_category_count must be an int")
        if not isinstance(self.exemption, TaxExemption):
            raise TypeError("exemption must be a TaxExemption")
        _check_text(self.reason, "reason", optional=True)
        _check_text(self.reason_code, "reason_code", optional=True)
        _set(self, amount=_to_decimal(self.amount, "amount"),
             base_amount=_to_optional_decimal(self.base_amount, "base_amount"),
             percentage=_to_optional_decimal(self.percentage, "percentage"),
             category=None if self.category is None else VatCategory(self.category),
             rate=_to_optional_decimal(self.rate, "rate"))

    @classmethod
    def percent_of(cls, base: _DecimalIn, percent: _DecimalIn, **fields: Any) -> "Adjustment":
        """``percent`` percent of ``base``, for example ``Adjustment.percent_of(250, 10)``.

        The amount is calculated as the core does; pass ``amount=`` to supply
        it instead (it must then match). Other keyword arguments set the
        remaining fields.
        """
        base_text, percent_text = _decimal(base), _decimal(percent)
        if fields.get("amount") is None:
            native = _call(_native.Adjustment.percent_of, base_text, percent_text)
            fields["amount"] = _call(native.value)
        return cls(base_amount=Decimal(base_text), percentage=Decimal(percent_text), **fields)

    def with_reason(self, reason: Optional[str] = None, code: Optional[str] = None) -> "Adjustment":
        """Return a copy with the reason text and/or reason code set."""
        return dataclasses.replace(self, reason=self.reason if reason is None else reason,
                                   reason_code=self.reason_code if code is None else code)

    def _line_native(self):
        """The native line adjustment (category and rate come from the line)."""
        base, percentage = self.base_amount, self.percentage
        if base is None or percentage is None:
            native = _call(_native.Adjustment.amount, _decimal(self.amount))
        else:
            native = _call(_native.Adjustment.percent_of, _decimal(base), _decimal(percentage))
            native = _call(native.supplied_amount, _decimal(self.amount))
        if self.reason is not None or self.reason_code is not None:
            native = _call(native.with_reason, self.reason, self.reason_code)
        return native

    def _document_native(self, charge: bool, category: VatCategory, rate: _DecimalIn, exemption: TaxExemption):
        """The native document-level entry, keeping the tax category count and an omitted rate."""
        native = _call(_native.AllowanceCharge.new, _flag(charge, "charge"), _decimal(self.amount),
                       self.reason, self.reason_code, int(category), _decimal(rate), exemption._native_value())
        native = _call(native.with_tax_category_count, self.tax_category_count)
        if self.base_amount is not None and self.percentage is not None:
            native = _call(native.with_percentage, _decimal(self.base_amount), _decimal(self.percentage))
        if self.omitted_rate:
            native = _call(native.omit_vat_rate)
        return native

    @classmethod
    def _from_native_entry(cls, native) -> "Adjustment":
        return _frozen(
            cls, amount=Decimal(_call(native.amount)), reason=_call(native.reason),
            reason_code=_call(native.reason_code), base_amount=_optional_decimal(_call(native.base_amount)),
            percentage=_optional_decimal(_call(native.percentage)), charge=_call(native.kind) == _CHARGE,
            category=VatCategory(_call(native.category)), rate=Decimal(_call(native.rate)),
            exemption=TaxExemption._from_native(_call(native.exemption)),
            tax_category_count=_call(native.tax_category_count), omitted_rate=not _call(native.has_vat_rate))

    @classmethod
    def _from_native_line(cls, native, charge: bool, category: VatCategory, rate: Decimal) -> "Adjustment":
        return _frozen(
            cls, amount=Decimal(_call(native.value)), reason=_call(native.reason),
            reason_code=_call(native.reason_code), base_amount=_optional_decimal(_call(native.base_amount)),
            percentage=_optional_decimal(_call(native.percentage)), charge=charge, category=category, rate=rate,
            exemption=TaxExemption(), tax_category_count=1, omitted_rate=False)



@dataclass(frozen=True)
class InvoiceLineItem:
    """A line item, as read from an invoice or added with ``InvoiceBuilder.add_item``.

    As input only ``description``, ``unit_code``, ``quantity``, ``unit_price``,
    ``vat_rate`` and ``vat_category`` are required: the line net amount
    (``total_amount``) and VAT (``vat_amount``) are calculated when omitted.
    A given ``total_amount`` must be within 0.01 of the calculation. A given
    ``vat_amount`` is kept and not compared, but it must be zero in a category
    other than standard. Values read from an invoice always carry them.

    Pass the amounts and the rate by keyword: a ``vat_rate`` and a ``vat_amount``
    in the wrong order are not noticed.
    """
    description: str
    unit_code: str
    quantity: Decimal
    unit_price: Decimal
    total_amount: Optional[Decimal] = None
    vat_rate: Decimal = field(default=None)  # type: ignore[assignment]  # required; defaulted to follow total_amount
    vat_amount: Optional[Decimal] = None
    vat_category: VatCategory = field(default=None)  # type: ignore[assignment]  # required
    id: Optional[str] = None
    exemption: TaxExemption = TaxExemption()
    document_references: tuple[OriginalInvoiceRef, ...] = ()
    tax_subtotals: tuple[VatBreakdown, ...] = ()
    item_price_base_quantity: Optional[Decimal] = None
    item_price_base_quantity_unit_code: Optional[str] = None
    item_gross_price: Optional[Decimal] = None
    item_price_discount: Optional[Decimal] = None
    adjustments: tuple[Adjustment, ...] = ()
    item_seller_identifier: Optional[Identifier] = None
    item_buyer_identifier: Optional[Identifier] = None
    item_standard_identifier: Optional[Identifier] = None
    omitted_vat_rate: bool = False
    omitted_tax_amount: bool = False
    omitted_gross_amount: bool = False
    #: The amount with VAT (KSA-12), as the XML states it: ``total_amount`` plus ``vat_amount``.
    #: Only a line that is read from an invoice has it, and it is ``None`` there if the line
    #: leaves the amount out of the XML. It is not an argument and does not take part in ``==``.
    gross_amount: Optional[Decimal] = field(default=None, init=False, compare=False)

    def __post_init__(self) -> None:
        for name in ("vat_rate", "vat_category"):
            if getattr(self, name) is None:
                raise TypeError(f"InvoiceLineItem() missing required argument: {name!r}")
        _check_text(self.description, "description")
        _check_text(self.unit_code, "unit_code")
        if not isinstance(self.exemption, TaxExemption):
            raise TypeError("exemption must be a TaxExemption")
        values: dict[str, Any] = {"vat_category": VatCategory(self.vat_category)}
        for name in ("quantity", "unit_price", "vat_rate"):
            values[name] = _to_decimal(getattr(self, name), name)
        for name in ("total_amount", "vat_amount", "item_price_base_quantity", "item_gross_price",
                     "item_price_discount"):
            values[name] = _to_optional_decimal(getattr(self, name), name)
        for name, kind in (("document_references", OriginalInvoiceRef), ("tax_subtotals", VatBreakdown),
                           ("adjustments", Adjustment)):
            items = tuple(getattr(self, name))
            if not all(isinstance(item, kind) for item in items):
                raise TypeError(f"{name} must contain {kind.__name__} values")
            values[name] = items
        for name in ("item_seller_identifier", "item_buyer_identifier", "item_standard_identifier"):
            values[name] = _identifier_in(getattr(self, name), name)
        _set(self, **values)

    @classmethod
    def prepayment(cls, description: str, reference: OriginalInvoiceRef,
                   *paid: VatBreakdown) -> "InvoiceLineItem":
        """The line that deducts an invoice for an advance payment.

        ZATCA requires the ID, issue date and issue time of that invoice in ``reference``. Its
        document type code is set to ``386``. ``paid`` is the amount before VAT and the VAT that
        it states, one value for each of its VAT categories and rates. A rate that a value omits
        is stated as zero, because ZATCA requires it here. The line itself is zero
        and has the VAT category and rate of the first one, so start with a category that this
        invoice also sells.

        ``InvoiceBuilder.build`` adds up the prepaid amount.
        """
        if not paid or not all(isinstance(value, VatBreakdown) for value in paid):
            raise TypeError("prepayment() takes one or more VatBreakdown values")
        item = _call(_native.InvoiceLineItem.prepayment, description,
                     _reference_in(reference)._native_value(), paid[0]._native_value())
        for value in paid[1:]:
            stated = dataclasses.replace(value, omitted_rate=False)
            item = _call(item.with_tax_subtotal, stated._native_value())
        # A copy without `gross_amount`, which only a line that was read from an invoice has.
        return dataclasses.replace(_Invoice._line_item_value(item))


_MAX_TIMEOUT_MS = 2**32 - 1


def _timeout_ms(value: Union[float, timedelta], name: str = "timeout") -> int:
    """Seconds (``int``/``float``) or ``timedelta`` -> whole milliseconds, rounded up."""
    if isinstance(value, timedelta):
        seconds = value.total_seconds()
    elif isinstance(value, (int, float)) and not isinstance(value, bool):
        seconds = float(value)
    else:
        raise TypeError(f"{name} must be a number of seconds, a datetime.timedelta, or None")
    if not math.isfinite(seconds) or seconds <= 0:
        raise ValueError(f"{name} must be a positive, finite duration")
    milliseconds = math.ceil(seconds * 1000)
    if milliseconds > _MAX_TIMEOUT_MS:
        raise ValueError(f"{name} must be at most {_MAX_TIMEOUT_MS / 1000:g} seconds")
    return milliseconds


def _response_limit(value: int) -> int:
    if isinstance(value, bool) or not isinstance(value, int):
        raise TypeError("max_response_bytes must be an int or None")
    if not 0 < value < 2**32:
        raise ValueError("max_response_bytes must be between 1 and 4294967295")
    return value


class _RequestPreparation:
    """The ``prepare_`` methods, which are the same in both clients and send nothing."""

    def _prepare(self, method: str, *args):
        raise NotImplementedError

    def prepare_request_compliance_csid(self, csr: Csr, otp: str) -> ComplianceRequest:
        """Prepare ``request_compliance_csid`` for ``send`` or your own HTTP client."""
        return ComplianceRequest._wrap(self._prepare("prepare_request_compliance_csid", csr, otp))

    def prepare_request_production_csid(self, ccsid: ComplianceCsid) -> ProductionRequest:
        """Prepare ``request_production_csid`` for ``send`` or your own HTTP client."""
        return ProductionRequest._wrap(self._prepare("prepare_request_production_csid", ccsid))

    def prepare_renew_csid(self, pcsid: ProductionCsid, csr: Csr, otp: str,
                           accept_language: Optional[str] = None) -> RenewalRequest:
        """Prepare ``renew_csid`` for ``send`` or your own HTTP client."""
        return RenewalRequest._wrap(self._prepare("prepare_renew_csid", pcsid, csr, otp, accept_language))

    def prepare_check_invoice_compliance(self, invoice: 'SignedInvoice', ccsid: ComplianceCsid) -> InvoiceRequest:
        """Prepare ``check_invoice_compliance`` for ``send`` or your own HTTP client."""
        return InvoiceRequest._wrap(self._prepare("prepare_check_invoice_compliance", invoice, ccsid))

    def prepare_report_simplified_invoice(self, invoice: 'SignedInvoice', pcsid: ProductionCsid, *,
                                          accept_language: Optional[str] = None) -> InvoiceRequest:
        """Prepare ``report_simplified_invoice`` for ``send`` or your own HTTP client."""
        return InvoiceRequest._wrap(self._prepare(
            "prepare_report_simplified_invoice", invoice, pcsid, accept_language))

    def prepare_clear_standard_invoice(self, invoice: 'SignedInvoice', pcsid: ProductionCsid, *,
                                       accept_language: Optional[str] = None) -> InvoiceRequest:
        """Prepare ``clear_standard_invoice`` for ``send`` or your own HTTP client.

        Leave ``accept_language`` unset, or ``en``: a ``ClearanceDisabledError`` is only
        recognised in English.
        """
        return InvoiceRequest._wrap(self._prepare(
            "prepare_clear_standard_invoice", invoice, pcsid, accept_language))

    def prepare_report_standard_invoice(self, invoice: 'SignedInvoice', pcsid: ProductionCsid, *,
                                        accept_language: Optional[str] = None) -> InvoiceRequest:
        """Prepare ``report_standard_invoice`` for ``send`` or your own HTTP client.

        Use it only after the clearance of this invoice raised ``ClearanceDisabledError``.
        """
        return InvoiceRequest._wrap(self._prepare(
            "prepare_report_standard_invoice", invoice, pcsid, accept_language))


class ZatcaClient(_RequestPreparation, _Owned):
    """Blocking ZATCA gateway client. Reuse one client: it keeps its connections open.

    Every setting is optional:

    ``timeout`` limits each whole request, from connecting until the response body
    is read, in seconds (``int``/``float``) or as a ``datetime.timedelta``. It is
    rounded up to whole milliseconds. A request that exceeds it raises
    ``NetworkError``, and ZATCA may still have processed it. The default is 60 seconds.

    ``connect_timeout`` limits making the connection, and counts towards
    ``timeout``. The default is 10 seconds.

    ``max_response_bytes`` limits the size of a response. A larger one raises
    ``NetworkError``. The default is 16 MiB.

    ``endpoint`` sends the requests, with the credentials and invoices in them, to
    another address: a test server, or a gateway that you are allowed to use. A
    production client only takes an ``https`` address, or ``http`` to this machine.

    ``proxy`` is the URL of an HTTP proxy for every request, or ``False`` to
    connect directly. By default, ``https`` requests use the proxy of the system. A
    production client does not take a proxy together with an ``http`` endpoint.

    ``disable_sandbox_clearance=True`` makes the sandbox answer every clearance as if ZATCA
    had disabled clearance, to try what your application does then. It changes nothing at
    ZATCA. For simulation and production it raises ``InvalidInputError``.
    """

    def __init__(self, config: Config, *, timeout: Optional[Union[float, timedelta]] = None,
                 connect_timeout: Optional[Union[float, timedelta]] = None,
                 max_response_bytes: Optional[int] = None, endpoint: Optional[str] = None,
                 proxy: Union[str, Literal[False], None] = None,
                 disable_sandbox_clearance: bool = False):
        builder = _call(_native.ZatcaClientBuilder.new, config)
        if timeout is not None:
            _call(builder.set_timeout, _timeout_ms(timeout))
        if connect_timeout is not None:
            _call(builder.set_connect_timeout, _timeout_ms(connect_timeout, "connect_timeout"))
        if max_response_bytes is not None:
            _call(builder.set_max_response_bytes, _response_limit(max_response_bytes))
        if endpoint is not None:
            _check_text(endpoint, "endpoint")
            _call(builder.set_endpoint, endpoint)
        if proxy is False:
            _call(builder.disable_proxy)
        elif proxy is not None:
            _check_text(proxy, "proxy")
            _call(builder.set_proxy, proxy)
        if _flag(disable_sandbox_clearance, "disable_sandbox_clearance"):
            _call(builder.disable_sandbox_clearance)
        self._attach(_call(builder.build))

    def _prepare(self, method: str, *args):
        return self._invoke(method, *args)

    def send(self, request: PreparedRequest) -> HttpResponse:
        """Send a prepared request once and return the response as it arrived, whatever its
        status is.

        Store it, then pass it to ``decode_response`` of the request. The methods below do
        both in one step. Raises ``NetworkError`` if no response arrived. Unless its
        ``is_unsent`` is true, ZATCA may have received the request.
        """
        kind = _SEND.get(type(request))
        if kind is None:
            raise TypeError("request must come from one of the prepare_ methods")
        return HttpResponse._wrap(self._invoke(f"_blocking_send_{kind}_request", request))

    def request_compliance_csid(self, csr: Csr, otp: str) -> ComplianceCsid:
        """Exchange a CSR and OTP for compliance CSID credentials."""
        return ComplianceCsid._wrap(self._invoke("_blocking_request_compliance_csid", csr, otp))

    def request_production_csid(self, ccsid: ComplianceCsid) -> ProductionCsid:
        """Exchange compliance credentials for production CSID credentials."""
        return ProductionCsid._wrap(self._invoke("_blocking_request_production_csid", ccsid))

    def renew_csid(self, pcsid: ProductionCsid, csr: Csr, otp: str, accept_language: Optional[str]=None) -> RenewalOutcome:
        """Renew production credentials with a new CSR and OTP. ZATCA normally returns
        ``ComplianceRequired``: the new certificate must pass the compliance checks first.

        ``accept_language`` is the language of ZATCA's messages: ``en``, the default, or ``ar``,
        with or without a region. Another value raises ``InvalidInputError``.
        """
        return _renewal_outcome(self._invoke("_blocking_renew_csid", pcsid, csr, otp, accept_language))

    def check_invoice_compliance(self, invoice: 'SignedInvoice', ccsid: ComplianceCsid) -> 'ValidationResponse':
        return ValidationResponse._wrap(self._invoke("_blocking_check_invoice_compliance", invoice, ccsid))

    def report_simplified_invoice(self, invoice: 'SignedInvoice', pcsid: ProductionCsid, *,
                                  accept_language: Optional[str] = None) -> 'ValidationResponse':
        """Report a simplified invoice.

        ``accept_language`` is the language of ZATCA's messages: ``en``, the default, or ``ar``,
        with or without a region. Another value raises ``InvalidInputError``.
        """
        return ValidationResponse._wrap(self._invoke("_blocking_report_simplified_invoice", invoice, pcsid, accept_language))

    def clear_standard_invoice(self, invoice: 'SignedInvoice', pcsid: ProductionCsid, *,
                               accept_language: Optional[str] = None) -> 'ValidationResponse':
        """Clear a standard invoice.

        Raises ``ClearanceDisabledError`` if ZATCA says that clearance is disabled. Then pass
        the same invoice to ``report_standard_invoice``. Only the English message is
        recognised, so leave ``accept_language`` unset, or ``en``.
        """
        return ValidationResponse._wrap(self._invoke("_blocking_clear_standard_invoice", invoice, pcsid, accept_language))

    def report_standard_invoice(self, invoice: 'SignedInvoice', pcsid: ProductionCsid, *,
                                accept_language: Optional[str] = None) -> 'ValidationResponse':
        """Report a standard invoice, credit note or debit note while ZATCA has disabled
        clearance. The response has no cleared invoice.

        Use it only after the clearance of this invoice raised ``ClearanceDisabledError``, and
        pass the same signed invoice. HTTP 409 raises ``ApiError`` here: ZATCA describes it as a
        duplicate only for simplified invoices. The invoice may already be reported, so read
        the message.

        ``accept_language`` is the language of ZATCA's messages: ``en``, the default, or ``ar``,
        with or without a region. Another value raises ``InvalidInputError``.
        """
        return ValidationResponse._wrap(self._invoke("_blocking_report_standard_invoice", invoice, pcsid, accept_language))


class _Invoice(_Owned):
    _repr_fields = ('id', 'uuid')

    @classmethod
    def from_xml(cls, xml: str):
        return cls._wrap(_call(cls._native_type.from_xml, xml))

    @classmethod
    def from_file(cls, path: _StrPath):
        return cls._wrap(_call(cls._native_type.from_file, os.fspath(path)))

    # Invoices are immutable once built or parsed, so their data is read from
    # the native object once, on first access, and cached. ``close()`` drops it.

    def close(self):
        with self._lock:
            self._cache = None
            super().close()

    def _get(self, name: str):
        with self._lock:
            self._require_open()
            cache = getattr(self, "_cache", None)
            if cache is None:
                cache = self._cache = self._read()
            return cache[name]

    def _read(self) -> dict[str, Any]:
        data = self._invoke("data")
        totals = self._invoke("totals")

        def get(name, *args):
            return _call(getattr(data, name), *args)

        def items(name, length, convert):
            return tuple(convert(get(name, i)) for i in range(get(length)))

        buyer, reference = get("buyer"), get("original_invoice_ref")
        values = {name: get(name) for name in (
            "id", "uuid", "issue_time", "currency", "previous_invoice_hash", "invoice_counter",
            "payment_means_code", "allowance_reason", "original_invoice_reason", "payment_instruction",
            "tax_currency", "purchase_order_id", "contract_id", "flags")}
        values.update(
            issue_date=_parse_date(get("issue_date")),
            issue_datetime=_parse_timestamp(get("issue_datetime")),
            vat_category=VatCategory(get("vat_category")),
            invoice_type_kind=InvoiceTypeKind(get("invoice_type_kind")),
            invoice_sub_type=InvoiceSubType(get("invoice_sub_type")),
            invoice_level_charge=Decimal(get("invoice_level_charge")),
            invoice_level_discount=Decimal(get("invoice_level_discount")),
            actual_delivery_date=_parse_date(get("actual_delivery_date")),
            latest_delivery_date=_parse_date(get("latest_delivery_date")),
            tax_currency_amount=_optional_decimal(get("tax_currency_amount")),
            seller=Party._from_native(get("seller")),
            buyer=None if buyer is None else Party._from_native(buyer),
            original_invoice_ref=None if reference is None else OriginalInvoiceRef._from_native(reference),
            notes=items("note_at", "notes_len", InvoiceNote._from_native),
            billing_references=items("billing_reference", "billing_references_len", OriginalInvoiceRef._from_native),
            payment_means=items("payment_means", "payment_means_len", PaymentMeans._from_native),
            adjustments=items("adjustment", "adjustments_len", Adjustment._from_native_entry),
            line_items=items("line_item", "line_items_len", self._line_item_value),
            totals=InvoiceTotals(**{name: Decimal(_call(getattr(totals, name)))
                                    for name in InvoiceTotals.__dataclass_fields__}),
            vat_breakdown=tuple(_vat_breakdown_value(_call(totals.vat_breakdown, i))
                                for i in range(_call(totals.vat_breakdown_len))),
        )
        return values

    @property
    def issue_time(self) -> str:
        """``HH:MM:SS`` (AST) or ``HH:MM:SSZ`` (UTC), as written in the invoice."""
        return self._get("issue_time")

    @property
    def issue_date(self) -> date:
        return self._get("issue_date")

    @property
    def id(self) -> str:
        return self._get("id")

    @property
    def uuid(self) -> str:
        """The invoice UUID text (core keeps it verbatim; it may not be RFC 4122)."""
        return self._get("uuid")

    @property
    def issue_datetime(self) -> datetime:
        """Issue time as a timezone-aware ``datetime``, on the clock that the invoice states.

        That is Riyadh time (``+03:00``) or UTC, so the date is the one on the invoice.
        """
        return self._get("issue_datetime")

    @property
    def currency(self) -> str:
        return self._get("currency")

    @property
    def previous_invoice_hash(self) -> str:
        return self._get("previous_invoice_hash")

    @property
    def invoice_counter(self) -> int:
        return self._get("invoice_counter")

    @property
    def payment_means_code(self) -> str:
        return self._get("payment_means_code")

    # COMPAT(1.0): callers of 0.8 read vat_category from an invoice; remove it.
    @property
    def vat_category(self) -> VatCategory:
        """Deprecated: only the category of the first line. ``vat_breakdown`` has all of them."""
        warnings.warn("vat_category is only the category of the first line: read vat_breakdown",
                      DeprecationWarning, stacklevel=2)
        return self._get("vat_category")

    @property
    def invoice_level_charge(self) -> Decimal:
        return self._get("invoice_level_charge")

    @property
    def invoice_level_discount(self) -> Decimal:
        return self._get("invoice_level_discount")

    @property
    def allowance_reason(self) -> Optional[str]:
        return self._get("allowance_reason")

    @property
    def seller(self) -> Party:
        return self._get("seller")

    @property
    def buyer(self) -> Optional[Party]:
        return self._get("buyer")

    @property
    def note(self) -> Optional[InvoiceNote]:
        """The first note, or ``None``."""
        notes = self._get("notes")
        return notes[0] if notes else None

    @property
    def invoice_type_kind(self) -> InvoiceTypeKind:
        return self._get("invoice_type_kind")

    @property
    def invoice_sub_type(self) -> InvoiceSubType:
        return self._get("invoice_sub_type")

    @property
    def original_invoice_ref(self) -> Optional[OriginalInvoiceRef]:
        return self._get("original_invoice_ref")

    @property
    def original_invoice_reason(self) -> Optional[str]:
        return self._get("original_invoice_reason")

    @property
    def actual_delivery_date(self) -> Optional[date]:
        return self._get("actual_delivery_date")

    @property
    def latest_delivery_date(self) -> Optional[date]:
        return self._get("latest_delivery_date")

    @property
    def payment_instruction(self) -> Optional[str]:
        return self._get("payment_instruction")

    @property
    def tax_currency(self) -> Optional[str]:
        return self._get("tax_currency")

    @property
    def tax_currency_amount(self) -> Optional[Decimal]:
        return self._get("tax_currency_amount")

    @property
    def notes(self) -> list[InvoiceNote]:
        return list(self._get("notes"))

    @property
    def billing_references(self) -> list[OriginalInvoiceRef]:
        return list(self._get("billing_references"))

    @property
    def payment_means(self) -> list[PaymentMeans]:
        return list(self._get("payment_means"))

    @property
    def purchase_order_id(self) -> Optional[str]:
        return self._get("purchase_order_id")

    @property
    def contract_id(self) -> Optional[str]:
        return self._get("contract_id")

    @property
    def adjustments(self) -> list[Adjustment]:
        """Document-level allowances and charges."""
        return list(self._get("adjustments"))

    @property
    def vat_breakdown(self) -> list[VatBreakdown]:
        return list(self._get("vat_breakdown"))

    @property
    def line_item_count(self) -> int:
        return len(self._get("line_items"))

    def line_item(self, index: int) -> InvoiceLineItem:
        line_items = self._get("line_items")
        if not 0 <= index < len(line_items):
            raise InvalidInputError("line item index out of range", details={"type": "binding_error"})
        return line_items[index]

    @staticmethod
    def _line_item_value(item) -> InvoiceLineItem:
        category = VatCategory(_call(item.vat_category))
        rate = Decimal(_call(item.vat_rate))
        return _frozen(
            InvoiceLineItem,
            description=_call(item.description), unit_code=_call(item.unit_code),
            quantity=Decimal(_call(item.quantity)), unit_price=Decimal(_call(item.unit_price)),
            total_amount=Decimal(_call(item.total_amount)), vat_rate=rate,
            vat_amount=Decimal(_call(item.vat_amount)), vat_category=category,
            id=_call(item.id), exemption=TaxExemption._from_native(_call(item.exemption)),
            document_references=tuple(OriginalInvoiceRef._from_native(_call(item.document_reference, i))
                                      for i in range(_call(item.document_references_len))),
            tax_subtotals=tuple(_vat_breakdown_value(_call(item.tax_subtotal, i))
                                for i in range(_call(item.tax_subtotals_len))),
            item_price_base_quantity=_optional_decimal(_call(item.item_price_base_quantity)),
            item_price_base_quantity_unit_code=_call(item.item_price_base_quantity_unit_code),
            item_gross_price=_optional_decimal(_call(item.item_gross_price)),
            item_price_discount=_optional_decimal(_call(item.item_price_discount)),
            adjustments=tuple(Adjustment._from_native_line(_call(item.adjustment, i),
                                                           _call(item.adjustment_kind, i) == _CHARGE,
                                                           category, rate)
                              for i in range(_call(item.adjustments_len))),
            item_seller_identifier=_optional_identifier(_call(item.item_seller_identifier)),
            item_buyer_identifier=_optional_identifier(_call(item.item_buyer_identifier)),
            item_standard_identifier=_optional_identifier(_call(item.item_standard_identifier)),
            omitted_vat_rate=not _call(item.has_vat_rate),
            omitted_tax_amount=not _call(item.has_tax_total),
            omitted_gross_amount=not _call(item.has_gross_amount),
            gross_amount=_optional_decimal(_call(item.gross_amount)))

    @property
    def line_items(self) -> list[InvoiceLineItem]:
        return list(self._get("line_items"))

    @property
    def totals(self) -> InvoiceTotals:
        return self._get("totals")

    @property
    def flags_raw(self) -> int:
        return self._get("flags")

    @property
    def flags(self) -> set[InvoiceFlag]:
        bits = self._get("flags")
        # Use the declared single-bit members rather than version-specific flag iteration.
        return {flag for flag in InvoiceFlag.__members__.values() if bits & flag.value}

    def _has_flag(self, flag: InvoiceFlag) -> bool:
        return bool(self._get("flags") & flag.value)

    def is_third_party(self) -> bool:
        return self._has_flag(InvoiceFlag.THIRD_PARTY)

    def is_nominal(self) -> bool:
        return self._has_flag(InvoiceFlag.NOMINAL)

    def is_export(self) -> bool:
        return self._has_flag(InvoiceFlag.EXPORT)

    def is_summary(self) -> bool:
        return self._has_flag(InvoiceFlag.SUMMARY)

    def is_self_billed(self) -> bool:
        return self._has_flag(InvoiceFlag.SELF_BILLED)

    def is_simplified(self) -> bool:
        return self._get("invoice_sub_type") == InvoiceSubType.SIMPLIFIED

    @property
    def xml(self) -> str:
        """The invoice XML."""
        return self._invoke("xml")

    def compute_invoice_hash(self) -> str:
        """Calculate the base64 invoice hash of this invoice's XML.

        Signing does not change it, and a signed invoice already stores it as
        ``invoice_hash``. For an unsigned invoice read from XML, this is the hash of
        ``xml``, which can differ from the hash of the source text.
        """
        return self._invoke("compute_invoice_hash")

    def hash(self) -> str:
        """Deprecated: renamed to ``compute_invoice_hash``."""
        _renamed("hash()", "compute_invoice_hash()")
        return self.compute_invoice_hash()

    def ensure_chain_position(self, position: ChainPosition) -> None:
        """Raise ``ValidationError`` unless the invoice has the position's counter and previous hash.

        The error has an issue for each value that differs. Nothing else about the
        invoice is checked.
        """
        self._invoke("ensure_chain_position", position)

class FinalizedInvoice(_Invoice):
    _native_type = _native.FinalizedInvoice
    _factories = "InvoiceBuilder.build(), FinalizedInvoice.from_xml(xml) or FinalizedInvoice.from_file(path)"

    @classmethod
    def from_xml(cls, xml: str) -> 'FinalizedInvoice':
        """Parse unsigned invoice XML."""
        return super().from_xml(xml)

    @classmethod
    def from_file(cls, path: _StrPath) -> 'FinalizedInvoice':
        """Read and parse an unsigned invoice XML file."""
        return super().from_file(path)

    def begin_signing(self, certificate: Certificate) -> PendingInvoiceSignature:
        """Prepare the invoice for an external signer (HSM, KMS, ...); the invoice stays usable."""
        return PendingInvoiceSignature._wrap(self._invoke("begin_signing", certificate))

    def begin_signing_at(self, certificate: Certificate, signing_time: _DateTimeIn) -> PendingInvoiceSignature:
        """``begin_signing`` at a time that you give: see ``sign_at``."""
        return PendingInvoiceSignature._wrap(
            self._invoke("begin_signing_at", certificate, _signing_time_text(signing_time)))

    def sign(self, signer: InvoiceSigner) -> SignedInvoice:
        with self._lock:
            try:
                return SignedInvoice._wrap(signer._invoke("sign", self))
            finally:
                self._cache = None  # consumed: later reads fail like other uses

    def sign_at(self, signer: InvoiceSigner, signing_time: _DateTimeIn) -> SignedInvoice:
        """``sign`` at a time that you give instead of the time of the system clock.

        For an application that decides with another clock, such as its database, and for
        tests. ``signing_time`` is an aware ``datetime`` or RFC 3339 text. The certificate
        must be valid then, and it is the signing time in the invoice, which states it in
        UTC and whole seconds. It uses up the invoice, like ``sign``.
        """
        signing_time = _signing_time_text(signing_time)
        with self._lock:
            try:
                return SignedInvoice._wrap(signer._invoke("sign_at", self, signing_time))
            finally:
                self._cache = None  # consumed: later reads fail like other uses


class SignedInvoice(_Invoice):
    _native_type = _native.SignedInvoice
    _factories = "FinalizedInvoice.sign(signer), SignedInvoice.from_xml(xml) or SignedInvoice.from_file(path)"

    @classmethod
    def from_xml(cls, xml: str) -> 'SignedInvoice':
        """Parse signed invoice XML, checking its local signature, digest and QR integrity."""
        return super().from_xml(xml)

    @classmethod
    def from_file(cls, path: _StrPath) -> 'SignedInvoice':
        """Read and parse a signed invoice XML file."""
        return super().from_file(path)

    @classmethod
    def from_submission_json(cls, json: str) -> 'SignedInvoice':
        """Read a signed invoice from the JSON that ``to_submission_json`` or the
        ``fatoora invoice-request`` command wrote.

        The invoice keeps the exact XML and passes the same checks as in ``from_xml``. The UUID
        and the hash in the JSON must be those of the XML. Changes that the invoice hash leaves
        out, such as other line endings or comments, are not noticed.
        """
        return cls._wrap(_call(_native.SignedInvoice.from_submission_json, json))

    def to_xml_base64(self) -> str:
        return self._invoke("to_xml_base64")

    def to_submission_json(self) -> str:
        """The JSON body that ZATCA receives when the invoice is reported, cleared or checked
        for compliance: the invoice hash, the UUID and the exact signed XML in base64.

        It has no credentials, but it does contain the whole invoice, so do not log it. The
        order of the fields and the spacing may change between versions of this library.
        """
        return self._invoke("to_submission_json")

    @property
    def qr_code(self) -> str:
        return self._invoke("qr_code")

    @property
    def invoice_hash(self) -> str:
        """The base64 invoice hash stored in the signed XML.

        The next invoice needs it as its ``previous_invoice_hash``. Signing and ``from_xml`` fail
        unless it matches the content. ZATCA's clearance does not change it.
        """
        return self._invoke("invoice_hash")

    @property
    def signature(self) -> str:
        return self._invoke("signature")

    @property
    def public_key(self) -> str:
        """The public key of the signing certificate as Base64 DER text, not a ``PublicKey``."""
        return self._invoke("public_key")

    @property
    def zatca_key_signature(self) -> Optional[str]:
        return self._invoke_optional("zatca_key_signature")

    @property
    def cert_hash(self) -> str:
        return self._invoke("cert_hash")

    @property
    def signed_props_hash(self) -> str:
        return self._invoke("signed_props_hash")

    @property
    def signing_time(self) -> datetime:
        """Signing time as a timezone-aware (UTC) ``datetime``."""
        return _parse_timestamp(self._invoke("signing_time"))

    @property
    def issuer(self) -> str:
        return self._invoke("issuer")

    @property
    def serial(self) -> str:
        return self._invoke("serial")

    def validate_for_issuance(self, position: 'ChainPosition', *,
                              evaluated_at: Optional[_DateTimeIn] = None) -> 'LocallyValidatedInvoice':
        """Check the invoice strictly, as the last step before you issue and send it.

        Runs every stage of the local ZATCA profile that applies, and checks that the invoice has
        the counter and previous hash of ``position``, and that the signing certificate has the VAT
        number of the seller (the buyer, if self-billed), permits this type of invoice and is within
        its validity period. A certificate that states no VAT number or no invoice types gives a
        warning.

        ``evaluated_at`` is the time for the time-dependent rules and the certificate: an aware
        ``datetime`` or RFC 3339 text, now by default.

        Raises ``IssuanceValidationError`` if a check finds an error, with every finding in
        ``findings``. Its ``report`` has the same shape as the one of the result, so you can
        store either as the record of the run. Success does not mean that ZATCA accepts the
        invoice.
        """
        return LocallyValidatedInvoice._wrap(
            self._invoke("validate_for_issuance", position, _evaluated_at_text(evaluated_at)))


class LocallyValidatedInvoice(_Owned):
    """A signed invoice that passed ``SignedInvoice.validate_for_issuance``, with its evidence.

    Only that method creates one; it cannot be built from a report. It does not mean that ZATCA
    accepted or cleared the invoice, that the certificate is trusted or not revoked, or that no
    other invoice took the same chain position.
    """
    _factories = "SignedInvoice.validate_for_issuance(position)"

    @property
    def invoice(self) -> SignedInvoice:
        """The invoice that was checked, with exactly the same XML."""
        return SignedInvoice._wrap(self._invoke("invoice"))

    @property
    def report(self) -> 'IssuanceReport':
        """The whole evidence, to store. Its outcome is always ``IssuanceOutcome.PASSED``."""
        return IssuanceReport._from_native(self._invoke("report"))

    @property
    def warnings(self) -> 'tuple[ZatcaFinding, ...]':
        """Every warning: those of the profile report, then those about the certificate."""
        return tuple(_finding_value(self._invoke("warning", i)) for i in range(self._invoke("warnings_len")))


class ChainPosition(_Owned):
    """The invoice counter (ICV) and previous invoice hash (PIH) that an invoice must have.

    Each device numbers its invoices from 1 and puts the hash of the invoice before
    into every new one. All its documents share this chain, credit and debit notes
    too, and a rejected document keeps its place.

    Nothing is stored here: save the counter and hash of each invoice you issue,
    and lock them while you issue the next one.
    """
    _repr_fields = ('invoice_counter', 'previous_invoice_hash')
    _factories = "ChainPosition.first(), ChainPosition.after(counter, hash) or ChainPosition.after_invoice(invoice)"

    @classmethod
    def first(cls) -> 'ChainPosition':
        """The position of a device's first invoice: counter 1 and the fixed initial hash."""
        return cls._wrap(_call(_native.ChainPosition.first))

    @classmethod
    def after(cls, previous_counter: int, previous_hash: str) -> 'ChainPosition':
        """The position after the invoice with this counter and hash.

        Pass the last invoice the device issued, even if it was rejected. Raises
        ``ValidationError`` if the counter is zero or has no successor, or if the hash
        is not the Base64 of a 32-byte SHA-256 digest.
        """
        return cls._wrap(_call(_native.ChainPosition.after, previous_counter, previous_hash))

    @classmethod
    def after_invoice(cls, previous: SignedInvoice) -> 'ChainPosition':
        """The position after a signed invoice, whose counter must not be zero."""
        return cls._wrap(_call(_native.ChainPosition.after_invoice, previous))

    @property
    def invoice_counter(self) -> int:
        """The invoice counter value (ICV) of the invoice at this position."""
        return self._invoke("invoice_counter")

    @property
    def previous_invoice_hash(self) -> str:
        """The previous invoice hash (PIH) of the invoice at this position."""
        return self._invoke("previous_invoice_hash")


class LineItemBuilder(_Owned):
    """Builds one line item for ``InvoiceBuilder.add_item``-style use; setters chain."""

    def __init__(self) -> None:
        self._attach(_call(_native.LineItemBuilder.new))

    def build(self) -> InvoiceLineItem:
        return FinalizedInvoice._line_item_value(self._invoke("build"))

    def _set(self, name, *args) -> "LineItemBuilder":
        self._invoke(name, *args)
        return self

    def set_item_name(self, value: str) -> "LineItemBuilder":
        return self._set("set_item_name", value)

    def set_invoiced_quantity_unit_code(self, value: str) -> "LineItemBuilder":
        return self._set("set_invoiced_quantity_unit_code", value)

    def set_item_price_base_quantity_unit_code(self, value: str) -> "LineItemBuilder":
        return self._set("set_item_price_base_quantity_unit_code", value)

    def set_id(self, value: str) -> "LineItemBuilder":
        return self._set("set_id", value)

    def set_invoiced_quantity(self, value: _DecimalIn) -> "LineItemBuilder":
        return self._set("set_invoiced_quantity", _decimal(value))

    def set_item_net_price(self, value: _DecimalIn) -> "LineItemBuilder":
        return self._set("set_item_net_price", _decimal(value))

    def set_item_gross_price(self, value: _DecimalIn) -> "LineItemBuilder":
        return self._set("set_item_gross_price", _decimal(value))

    def set_item_price_discount(self, value: _DecimalIn) -> "LineItemBuilder":
        return self._set("set_item_price_discount", _decimal(value))

    def set_item_price_base_quantity(self, value: _DecimalIn) -> "LineItemBuilder":
        return self._set("set_item_price_base_quantity", _decimal(value))

    def set_tax_total_present(self, present: bool) -> "LineItemBuilder":
        return self._set("set_tax_total_present", present)

    def set_gross_amount_present(self, present: bool) -> "LineItemBuilder":
        return self._set("set_gross_amount_present", present)

    def set_line_net_amount(self, value: _DecimalIn) -> "LineItemBuilder":
        return self._set("set_line_net_amount", _decimal(value))

    def set_line_vat_amount(self, value: _DecimalIn) -> "LineItemBuilder":
        return self._set("set_line_vat_amount", _decimal(value))

    def set_line_amount_with_vat(self, value: _DecimalIn) -> "LineItemBuilder":
        return self._set("set_line_amount_with_vat", _decimal(value))

    def set_vat_rate(self, value: _DecimalIn) -> "LineItemBuilder":
        return self._set("set_vat_rate", _decimal(value))

    def set_vat_category(self, value: VatCategory) -> "LineItemBuilder":
        return self._set("set_vat_category", int(value))

    def set_exemption(self, value: TaxExemption) -> "LineItemBuilder":
        return self._set("set_exemption", value._native_value())

    def add_allowance(self, value: Adjustment) -> "LineItemBuilder":
        """Add a line allowance; its VAT category and rate are the line's."""
        return self._set("add_allowance", _adjustment_in(value, "add_allowance")._line_native())

    def add_charge(self, value: Adjustment) -> "LineItemBuilder":
        """Add a line charge; its VAT category and rate are the line's."""
        return self._set("add_charge", _adjustment_in(value, "add_charge")._line_native())

    def add_document_reference(self, value: OriginalInvoiceRef) -> "LineItemBuilder":
        return self._set("add_document_reference", _reference_in(value)._native_value())

    def add_tax_subtotal(self, value: VatBreakdown) -> "LineItemBuilder":
        return self._set("add_tax_subtotal", value._native_value())

    def set_item_seller_identifier(self, value: Union[str, Identifier], scheme: Optional[str] = None) -> "LineItemBuilder":
        return self._set("set_item_seller_identifier", *_identifier_args(value, scheme))

    def set_item_buyer_identifier(self, value: Union[str, Identifier], scheme: Optional[str] = None) -> "LineItemBuilder":
        return self._set("set_item_buyer_identifier", *_identifier_args(value, scheme))

    def set_item_standard_identifier(self, value: Union[str, Identifier], scheme: Optional[str] = None) -> "LineItemBuilder":
        return self._set("set_item_standard_identifier", *_identifier_args(value, scheme))


def _identifier_args(value: Union[str, Identifier], scheme: Optional[str]) -> tuple[str, Optional[str]]:
    if isinstance(value, Identifier):
        if scheme is not None:
            raise TypeError("pass the scheme in the Identifier, not as a separate argument")
        return value.value, value.scheme
    return value, scheme


def _adjustment_in(value: Adjustment, method: str) -> Adjustment:
    if not isinstance(value, Adjustment):
        raise TypeError(f"{method}() takes an Adjustment")
    return value


def _party_only(method: str, others: dict[str, Any]) -> None:
    given = sorted(name for name, value in others.items() if value is not None)
    if given:
        raise TypeError(f"{method}(): pass either a Party or the party fields, not both (got {', '.join(given)})")


def _reference_in(value: OriginalInvoiceRef) -> OriginalInvoiceRef:
    if not isinstance(value, OriginalInvoiceRef):
        raise TypeError("expected an OriginalInvoiceRef")
    return value


_ADDRESS_FIELDS = ("country_code", "city", "street", "building_number", "postal_code")


def _party_address(method: str, address: Optional[Address], fields: dict[str, Optional[str]],
                   province: Optional[str]) -> Address:
    given = [name for name, value in fields.items() if value is not None]
    if address is not None:
        if not isinstance(address, Address):
            raise TypeError(f"{method}(): address must be an Address")
        if given or province is not None:
            raise TypeError(f"{method}(): pass either address=Address(...) or the address fields, not both "
                            f"(got {', '.join(given + (['province'] if province is not None else []))})")
        return address
    missing = [name for name in _ADDRESS_FIELDS if fields[name] is None]
    if missing:
        raise TypeError(f"{method}() missing required keyword argument(s): {', '.join(missing)} "
                        "(or pass address=Address(...))")
    return Address(**fields, province=province)  # type: ignore[arg-type]


class InvoiceBuilder(_Owned):
    """Builds an invoice. Setters return the builder, so calls chain.

    Pass the header fields as keyword arguments, use the setters, or mix both::

        invoice = (InvoiceBuilder(InvoiceTypeKind.TAX, InvoiceSubType.SIMPLIFIED,
                                  id="INV-1", uuid=uuid4(), issue_datetime=now,
                                  currency="SAR", chain_position=ChainPosition.first())
                   .set_seller(Party("Acme", address, vat_id="399999999900003"))
                   .add_line_item("Item", 1, "PCE", 100, 15, VatCategory.STANDARD)
                   .build())

    ``seller=`` and ``buyer=`` take a :class:`Party` (see ``set_seller``/``set_buyer``).
    ``vat_category=`` is deprecated and has no effect: every line has its own.
    """

    def __init__(self, invoice_type: InvoiceTypeKind, invoice_subtype: InvoiceSubType, *,
                 id: Optional[str] = None,
                 uuid: Optional[_UuidIn] = None,
                 issue_datetime: Optional[_DateTimeIn] = None,
                 currency: Optional[str] = None,
                 previous_invoice_hash: Optional[str] = None,
                 invoice_counter: Optional[int] = None,
                 vat_category: Optional[VatCategory] = None,
                 flags: Optional[Union[int, InvoiceFlag]] = None,
                 original_invoice: Optional[OriginalInvoiceRef] = None,
                 original_invoice_reason: Optional[str] = None,
                 seller: Optional[Party] = None,
                 buyer: Optional[Party] = None,
                 chain_position: Optional[ChainPosition] = None) -> None:
        if original_invoice is not None:
            if original_invoice_reason is None:
                raise TypeError("InvoiceBuilder(): original_invoice requires original_invoice_reason")
            handle = _call(_native.InvoiceBuilder.new_with_reference, int(invoice_type), int(invoice_subtype),
                           _reference_in(original_invoice)._native_value(), original_invoice_reason)
        else:
            handle = _call(_native.InvoiceBuilder.new, int(invoice_type), int(invoice_subtype),
                           None, None, None, original_invoice_reason)
        self._attach(handle)
        if vat_category is not None:
            _invoice_category("InvoiceBuilder(vat_category=...)")
        for name, value in (("set_id", id), ("set_uuid", uuid), ("set_issue_datetime", issue_datetime),
                            ("set_currency", currency), ("set_previous_invoice_hash", previous_invoice_hash),
                            ("set_invoice_counter", invoice_counter),
                            ("set_flags", flags), ("set_seller", seller), ("set_buyer", buyer),
                            ("set_chain_position", chain_position)):
            if value is not None:
                getattr(self, name)(value)

    def _set(self, name, *args) -> "InvoiceBuilder":
        self._invoke(name, *args)
        return self

    # --- header ---------------------------------------------------------------------

    def set_id(self, invoice_id: str) -> "InvoiceBuilder":
        return self._set("set_id", invoice_id)

    def set_uuid(self, uuid: _UuidIn) -> "InvoiceBuilder":
        return self._set("set_uuid", _uuid_text(uuid))

    def set_issue_datetime(self, issue_datetime: _DateTimeIn) -> "InvoiceBuilder":
        """Accepts a timezone-aware ``datetime``, which is written in Riyadh time, or text.

        Text is ``YYYY-MM-DDTHH:MM:SS`` in Riyadh time, or with a final ``Z`` in UTC. Between
        00:00 and 03:00 in Riyadh, the UTC date is the day before, which can be in another
        tax period. Riyadh time can also end with ``+03:00``; another offset is an error.
        """
        return self._set("set_issue_datetime", _timestamp_text(issue_datetime, "issue_datetime"))

    def set_currency(self, currency_code: str) -> "InvoiceBuilder":
        return self._set("set_currency", currency_code)

    def set_previous_invoice_hash(self, previous_invoice_hash: str) -> "InvoiceBuilder":
        """Set the base64 hash of the invoice issued before this one.

        Take it from that invoice's ``invoice_hash``. It is not a checksum of the XML
        file, and the builder does not check it.
        """
        return self._set("set_previous_invoice_hash", previous_invoice_hash)

    def set_invoice_counter(self, invoice_counter: int) -> "InvoiceBuilder":
        return self._set("set_invoice_counter", invoice_counter)

    def set_chain_position(self, chain_position: ChainPosition) -> "InvoiceBuilder":
        """Set the invoice counter and the previous invoice hash together.

        Building fails if either was also set on its own to another value.
        """
        return self._set("set_chain_position", chain_position)

    def set_vat_category(self, vat_category: VatCategory) -> "InvoiceBuilder":
        """Deprecated: has no effect, because every line has its own VAT category."""
        _invoice_category("set_vat_category()")
        return self._set("set_vat_category", int(vat_category))

    def set_flags(self, flags: Union[int, InvoiceFlag]) -> "InvoiceBuilder":
        return self._set("set_flags", int(flags))

    def set_delivery(self, actual: Optional[_DateIn] = None, latest: Optional[_DateIn] = None) -> "InvoiceBuilder":
        return self._set("set_delivery", _date_text(actual, "actual"), _date_text(latest, "latest"))

    def set_tax_currency(self, currency: str, amount: _DecimalIn) -> "InvoiceBuilder":
        return self._set("set_tax_currency", currency, _decimal(amount))

    def set_payment_instruction(self, instruction: str) -> "InvoiceBuilder":
        """Set the reason for a credit or debit note: the first note of every payment means.

        ZATCA wants a note on each one (BR-KSA-17). In other invoices it only goes on the
        first payment means.

        The payment means can be added before or after this call, and their own notes follow.
        If a payment means already starts with the same text, it is not repeated there.
        Replaces the note of an earlier call and ``original_invoice_reason``, but no note of a
        payment means.
        """
        return self._set("set_payment_instruction", instruction)

    def set_prepaid_amount(self, amount: _DecimalIn) -> "InvoiceBuilder":
        return self._set("set_prepaid_amount", _decimal(amount))

    def set_payable_rounding_amount(self, amount: _DecimalIn) -> "InvoiceBuilder":
        return self._set("set_payable_rounding_amount", _decimal(amount))

    def set_purchase_order_id(self, value: str) -> "InvoiceBuilder":
        return self._set("set_purchase_order_id", value)

    def set_contract_id(self, value: str) -> "InvoiceBuilder":
        return self._set("set_contract_id", value)

    def add_note(self, text: str, *, language: Optional[str] = None) -> "InvoiceBuilder":
        return self._set("add_note", language, text)

    def add_billing_reference(self, value: OriginalInvoiceRef) -> "InvoiceBuilder":
        return self._set("add_billing_reference", _reference_in(value)._native_value())

    def add_payment_means(self, value: PaymentMeans) -> "InvoiceBuilder":
        if not isinstance(value, PaymentMeans):
            raise TypeError("add_payment_means() takes a PaymentMeans")
        return self._set("add_payment_means", value._native_value())

    # --- parties ----------------------------------------------------------------------

    def set_seller(self, name: Union[str, Party], *, vat_id: Optional[str] = None,
                   address: Optional[Address] = None,
                   country_code: Optional[str] = None, city: Optional[str] = None,
                   street: Optional[str] = None, building_number: Optional[str] = None,
                   postal_code: Optional[str] = None, additional_street: Optional[str] = None,
                   additional_number: Optional[str] = None, district: Optional[str] = None,
                   province: Optional[str] = None, other_id: Optional[str] = None,
                   other_id_scheme: Optional[str] = None) -> "InvoiceBuilder":
        """Set the seller from a :class:`Party` (with an address and VAT ID), or from
        ``name``, ``vat_id=`` and ``address=Address(...)`` or the address fields."""
        fields = dict(country_code=country_code, city=city, street=street, building_number=building_number,
                      postal_code=postal_code, additional_street=additional_street,
                      additional_number=additional_number, district=district)
        if isinstance(name, Party):
            _party_only("set_seller", dict(fields, vat_id=vat_id, address=address, province=province,
                                           other_id=other_id, other_id_scheme=other_id_scheme))
            return self._apply_party(True, name)
        if vat_id is None:
            raise TypeError("set_seller() missing required keyword argument: 'vat_id'")
        resolved = _party_address("set_seller", address, fields, province)
        return self._set("set_seller", name, resolved._native_value(), vat_id, other_id, other_id_scheme)

    def set_buyer(self, name: Union[str, Party], *, address: Optional[Address] = None,
                  country_code: Optional[str] = None, city: Optional[str] = None,
                  street: Optional[str] = None, building_number: Optional[str] = None,
                  postal_code: Optional[str] = None, vat_id: Optional[str] = None,
                  other_id: Optional[str] = None, other_id_scheme: Optional[str] = None,
                  additional_street: Optional[str] = None, additional_number: Optional[str] = None,
                  district: Optional[str] = None, province: Optional[str] = None) -> "InvoiceBuilder":
        """Set the buyer from a :class:`Party` (its address is optional), or from
        ``name`` and ``address=Address(...)`` or the address fields."""
        fields = dict(country_code=country_code, city=city, street=street, building_number=building_number,
                      postal_code=postal_code, additional_street=additional_street,
                      additional_number=additional_number, district=district)
        if isinstance(name, Party):
            _party_only("set_buyer", dict(fields, vat_id=vat_id, address=address, province=province,
                                          other_id=other_id, other_id_scheme=other_id_scheme))
            return self._apply_party(False, name)
        resolved = _party_address("set_buyer", address, fields, province)
        return self._set("set_buyer", name, resolved._native_value(), vat_id, other_id, other_id_scheme)

    def _apply_party(self, seller: bool, party: Party) -> "InvoiceBuilder":
        role = "seller" if seller else "buyer"
        vat_id = None if party.vat_id is None else party.vat_id.value
        other = party.other_id
        other_args = (None, None) if other is None else (other.value, other.scheme)
        if seller:
            if party.address is None or vat_id is None:
                raise ValueError("the seller Party needs an address and a vat_id")
            self._invoke("set_seller", party.name, party.address._native_value(), vat_id, *other_args)
        elif party.address is None:
            self._invoke("set_buyer_without_address", party.name, vat_id, *other_args)
        else:
            self._invoke("set_buyer", party.name, party.address._native_value(), vat_id, *other_args)
        for identifier in party.identifiers[1:]:
            self._invoke(f"add_{role}_identifier", identifier.value, identifier.scheme)
        return self

    def set_buyer_without_address(self, name: str, vat_id: Optional[str] = None, other_id: Optional[str] = None, scheme: Optional[str] = None) -> "InvoiceBuilder":
        return self._set("set_buyer_without_address", name, vat_id, other_id, scheme)

    def add_seller_identifier(self, value: Union[str, Identifier], scheme: Optional[str] = None) -> "InvoiceBuilder":
        """Deprecated: give the seller its identifiers, ``Party(..., identifiers=(...))``.

        Adds an identifier to the seller that is set, and fails if none is."""
        _party_identifier("add_seller_identifier")
        return self._set("add_seller_identifier", *_identifier_args(value, scheme))

    def add_buyer_identifier(self, value: Union[str, Identifier], scheme: Optional[str] = None) -> "InvoiceBuilder":
        """Deprecated: give the buyer its identifiers, ``Party(..., identifiers=(...))``.

        Adds an identifier to the buyer that is set, and fails if none is."""
        _party_identifier("add_buyer_identifier")
        return self._set("add_buyer_identifier", *_identifier_args(value, scheme))

    # --- lines ------------------------------------------------------------------------

    def add_line_item(self, description: str, quantity: _DecimalIn, unit_code: str, unit_price: _DecimalIn, vat_rate: _DecimalIn, vat_category: VatCategory, *, id: Optional[str] = None, exemption: TaxExemption = TaxExemption(), document_references: tuple[OriginalInvoiceRef, ...] = (), tax_subtotals: tuple[VatBreakdown, ...] = ()) -> "InvoiceBuilder":
        item = _call(_native.InvoiceLineItem.new, description, _decimal(quantity), unit_code, _decimal(unit_price), _decimal(vat_rate), int(vat_category))
        item = _call(item.with_metadata, id, exemption._native_value())
        for ref in document_references:
            item = _call(item.with_document_reference, _reference_in(ref)._native_value())
        for tax in tax_subtotals:
            native = tax._native_value()
            item = _call(item.with_tax_subtotal, native)
        return self._set("add_item", item)

    def add_item(self, item: InvoiceLineItem) -> "InvoiceBuilder":
        """Add a line item. ``total_amount`` and ``vat_amount`` are calculated when ``None``."""
        if not isinstance(item, InvoiceLineItem):
            raise TypeError("add_item() takes an InvoiceLineItem")
        b = LineItemBuilder()
        b.set_item_name(item.description)
        b.set_invoiced_quantity(item.quantity)
        if item.unit_code:
            b.set_invoiced_quantity_unit_code(item.unit_code)
        b.set_item_net_price(item.unit_price)
        if not item.omitted_vat_rate:
            b.set_vat_rate(item.vat_rate)
        elif item.vat_rate != 0:
            raise ValueError("omitted VAT rate must be zero")
        b.set_vat_category(item.vat_category)
        if item.total_amount is not None:
            b.set_line_net_amount(item.total_amount)
        if item.vat_amount is not None:
            b.set_line_vat_amount(item.vat_amount)
        b.set_tax_total_present(not item.omitted_tax_amount)
        b.set_gross_amount_present(not item.omitted_gross_amount)
        b.set_exemption(item.exemption)
        if item.id is not None:
            b.set_id(item.id)
        for name in ("item_price_base_quantity", "item_price_base_quantity_unit_code", "item_gross_price", "item_price_discount"):
            value = getattr(item, name)
            if value is not None:
                getattr(b, "set_" + name)(value)
        for name in ("item_seller_identifier", "item_buyer_identifier", "item_standard_identifier"):
            value = getattr(item, name)
            if value is not None:
                getattr(b, "set_" + name)(value)
        for adjustment in item.adjustments:
            (b.add_charge if adjustment.charge else b.add_allowance)(adjustment)
        for ref in item.document_references:
            b.add_document_reference(ref)
        for tax in item.tax_subtotals:
            b.add_tax_subtotal(tax)
        return self._set("add_item", b._invoke("build"))

    # --- document totals --------------------------------------------------------------

    def add_vat_breakdown(self, value: VatBreakdown) -> "InvoiceBuilder":
        return self._set("add_vat_breakdown", value._native_value())

    def add_tax_exemption(self, category: VatCategory, rate: _DecimalIn, exemption: TaxExemption) -> "InvoiceBuilder":
        return self._set("add_tax_exemption", int(category), _decimal(rate), exemption._native_value())

    def add_allowance(self, value: Adjustment, category: Optional[VatCategory] = None,
                      rate: Optional[_DecimalIn] = None, exemption: Optional[TaxExemption] = None) -> "InvoiceBuilder":
        """Append a document-level allowance (discount) in ``category`` at ``rate``.

        ``category``, ``rate`` and ``exemption`` default to the adjustment's own fields.
        """
        return self._add_document_adjustment(False, value, category, rate, exemption, "add_allowance")

    def add_charge(self, value: Adjustment, category: Optional[VatCategory] = None,
                   rate: Optional[_DecimalIn] = None, exemption: Optional[TaxExemption] = None) -> "InvoiceBuilder":
        """Append a document-level charge in ``category`` at ``rate``.

        ``category``, ``rate`` and ``exemption`` default to the adjustment's own fields.
        """
        return self._add_document_adjustment(True, value, category, rate, exemption, "add_charge")

    def add_adjustment(self, adjustment: Adjustment) -> "InvoiceBuilder":
        """Append a document-level allowance or charge described entirely by ``adjustment``:
        its ``charge`` flag, VAT ``category`` and ``rate`` (all required here), exemption,
        tax category count and omitted rate. Values read from ``invoice.adjustments``
        round-trip through it unchanged."""
        return self._add_document_adjustment(adjustment.charge if isinstance(adjustment, Adjustment) else False,
                                             adjustment, None, None, None, "add_adjustment")

    def _add_document_adjustment(self, charge: bool, value: Adjustment, category: Optional[VatCategory],
                                 rate: Optional[_DecimalIn], exemption: Optional[TaxExemption],
                                 method: str) -> "InvoiceBuilder":
        if not isinstance(value, Adjustment):
            raise TypeError(f"{method}() takes an Adjustment")
        category = value.category if category is None else category
        rate = value.rate if rate is None else rate
        if category is None or rate is None:
            raise TypeError(f"{method}() needs a VAT category and rate: pass them as arguments "
                            "or set them on the Adjustment")
        exemption = value.exemption if exemption is None else exemption
        return self._set("add_adjustment", value._document_native(charge, VatCategory(category), rate, exemption))

    def build(self) -> FinalizedInvoice:
        with self._lock:
            self._require_open()
            return FinalizedInvoice._wrap(self._invoke("build"))


# --- local validation -----------------------------------------------------------------

class ZatcaStage(str, Enum):
    """Validation stage, in execution order. Values are the JSON wire names."""
    UNKNOWN = "unknown"
    XSD = "xsd"
    CEN = "cen"
    KSA = "ksa"
    SIGNATURE = "signature"
    QR = "qr"
    PREVIOUS_INVOICE_HASH = "previous_invoice_hash"

class ZatcaStageStatus(str, Enum):
    UNKNOWN = "unknown"
    NOT_RUN = "not_run"
    COMPLETED = "completed"
    NOT_APPLICABLE = "not_applicable"
    CONTEXT_REQUIRED = "context_required"
    EVALUATION_FAILED = "evaluation_failed"

class Severity(str, Enum):
    WARNING = "warning"
    ERROR = "error"

class ValidationLayer(str, Enum):
    UNKNOWN = "unknown"
    FIELD_CHECKS = "field_checks"
    XSD = "xsd"
    BUSINESS_RULES = "business_rules"
    SIGNATURE = "signature"
    QR = "qr"
    PREVIOUS_INVOICE_HASH = "previous_invoice_hash"
    INVOICE_COUNTER = "invoice_counter"
    CERTIFICATE = "certificate"

class ValidationLocationKind(str, Enum):
    UNKNOWN = "unknown"
    FIELD = "field"
    X_PATH = "x_path"
    XML = "xml"


def _wire_enum(cls, value):
    # Unknown future values degrade to UNKNOWN rather than failing the report.
    try:
        return cls(_native_enum_wire(value))
    except ValueError:
        return cls("unknown")


@dataclass(frozen=True)
class ValidationLocation:
    """Where a finding applies: a model field path, an XPath, or XML line/column."""
    kind: ValidationLocationKind
    path: Optional[str] = None
    line: Optional[int] = None
    column: Optional[int] = None

@dataclass(frozen=True)
class ZatcaFinding:
    severity: Severity
    layer: ValidationLayer
    code: str
    message: str
    location: Optional[ValidationLocation] = None
    assertion_site: Optional[str] = None

def _finding_value(native) -> ZatcaFinding:
    kind = _call(native.location_kind)
    location = None if kind is None else ValidationLocation(
        _wire_enum(ValidationLocationKind, kind), _call(native.location_path),
        _call(native.location_line), _call(native.location_column))
    return ZatcaFinding(
        _wire_enum(Severity, _call(native.severity)), _wire_enum(ValidationLayer, _call(native.layer)),
        _call(native.code), _call(native.message), location, _call(native.assertion_site))

@dataclass(frozen=True)
class ZatcaRuleSource:
    """The bundled stylesheet a business-rule stage ran, with its SHA-256."""
    stylesheet: str
    sha256: str

@dataclass(frozen=True)
class ZatcaStageReport:
    stage: ZatcaStage
    status: ZatcaStageStatus
    findings: tuple[ZatcaFinding, ...] = ()
    evaluated_assertions: tuple[str, ...] = ()
    provenance: Optional[ZatcaRuleSource] = None

@dataclass(frozen=True)
class ZatcaReport:
    """Local ZATCA validation report (``validate_zatca``).

    ``is_valid`` is the verdict: no error findings *and* complete coverage.
    """
    is_valid: bool
    is_complete: bool
    has_errors: bool
    stages: tuple[ZatcaStageReport, ...]
    evaluated_at: datetime
    profile: str
    schema_version: int
    _json: str = field(default="", repr=False, compare=False)

    @property
    def findings(self) -> tuple[ZatcaFinding, ...]:
        """Every finding, in stage order."""
        return tuple(finding for stage in self.stages for finding in stage.findings)

    @property
    def errors(self) -> tuple[ZatcaFinding, ...]:
        return tuple(f for f in self.findings if f.severity is Severity.ERROR)

    @property
    def warnings(self) -> tuple[ZatcaFinding, ...]:
        return tuple(f for f in self.findings if f.severity is Severity.WARNING)

    def stage(self, stage: ZatcaStage) -> Optional[ZatcaStageReport]:
        """The report for one stage, or ``None`` if it is not in the report."""
        stage = ZatcaStage(stage)
        return next((s for s in self.stages if s.stage is stage), None)

    def to_json(self) -> str:
        """The report as JSON (the cross-language report schema)."""
        return self._json

    def to_dict(self) -> dict[str, Any]:
        """The report as plain JSON-compatible data."""
        return json.loads(self._json)

    @classmethod
    def _from_native(cls, report) -> "ZatcaReport":
        stages = []
        for i in range(_call(report.stages_len)):
            stage = _call(report.stage, i)
            findings = [_finding_value(_call(stage.finding, j)) for j in range(_call(stage.findings_len))]
            source = _call(stage.provenance)
            stages.append(ZatcaStageReport(
                _wire_enum(ZatcaStage, _call(stage.stage)), _wire_enum(ZatcaStageStatus, _call(stage.status)),
                tuple(findings),
                tuple(_call(stage.evaluated_assertion, j) for j in range(_call(stage.evaluated_assertions_len))),
                None if source is None else ZatcaRuleSource(_call(source.stylesheet), _call(source.sha256))))
        return cls(_call(report.is_valid), _call(report.is_complete), _call(report.has_errors), tuple(stages),
                   _parse_timestamp(_call(report.evaluated_at)), _call(report.profile),
                   _call(report.schema_version), _call(report.to_json))


class IssuanceOutcome(str, Enum):
    """How ``SignedInvoice.validate_for_issuance`` ended."""
    #: Every check completed and none found an error.
    PASSED = "passed"
    #: The checks ran and at least one found an error.
    REJECTED = "rejected"
    #: Validation stopped before every check was complete, so nothing is established.
    INCOMPLETE = "incomplete"


@dataclass(frozen=True)
class IssuanceReport:
    """Everything one run of ``SignedInvoice.validate_for_issuance`` established.

    This is the record to store, whether the invoice passed or not. ``outcome`` is the
    verdict on the whole run. ``profile_report`` is the report of the ZATCA profile alone, as
    from ``validate_zatca``: it can be valid in a rejected run, when only the counter or the
    certificate is wrong. Those checks are not part of the profile, and their findings are in
    ``additional_findings``.
    """
    outcome: IssuanceOutcome
    profile_report: ZatcaReport
    additional_findings: tuple[ZatcaFinding, ...] = ()
    _json: str = field(default="", repr=False, compare=False)

    @property
    def findings(self) -> tuple[ZatcaFinding, ...]:
        """Every finding: those of the profile report, then the additional ones."""
        return self.profile_report.findings + self.additional_findings

    @property
    def errors(self) -> tuple[ZatcaFinding, ...]:
        return tuple(f for f in self.findings if f.severity is Severity.ERROR)

    @property
    def warnings(self) -> tuple[ZatcaFinding, ...]:
        return tuple(f for f in self.findings if f.severity is Severity.WARNING)

    def to_json(self) -> str:
        """The report as JSON (the cross-language report schema)."""
        return self._json

    def to_dict(self) -> dict[str, Any]:
        """The report as plain JSON-compatible data."""
        return json.loads(self._json)

    @classmethod
    def _from_native(cls, report) -> "IssuanceReport":
        additional = tuple(_finding_value(_call(report.additional_finding, i))
                           for i in range(_call(report.additional_findings_len)))
        return cls(IssuanceOutcome(_native_enum_wire(_call(report.outcome))),
                   ZatcaReport._from_native(_call(report.profile_report)), additional, _call(report.to_json))


def _validated_text(name: str, value: Optional[str]) -> Optional[str]:
    if value is not None and not isinstance(value, str):
        raise TypeError(f"{name} must be a string or None")
    if value is not None and "\x00" in value:
        raise ValueError(f"{name} contains interior NUL")
    return value


def _time_text(name: str, value: Optional[_DateTimeIn]) -> Optional[str]:
    if isinstance(value, datetime):
        if value.tzinfo is None or value.utcoffset() is None:
            raise ValueError(f"{name} must be timezone-aware")
        return value.isoformat()
    return _validated_text(name, value)


def _evaluated_at_text(value: Optional[_DateTimeIn]) -> Optional[str]:
    return _time_text("evaluated_at", value)


def _signing_time_text(value: _DateTimeIn) -> str:
    if value is None:
        raise TypeError("signing_time must be an aware datetime or RFC 3339 text")
    return _time_text("signing_time", value)


def _validate_zatca_native(xml: str, previous_invoice_hash: Optional[str], evaluated_at: Optional[_DateTimeIn]):
    if not isinstance(xml, str):
        raise TypeError("xml must be a string")
    evaluated_at = _evaluated_at_text(evaluated_at)
    _validated_text("xml", xml)
    _validated_text("previous_invoice_hash", previous_invoice_hash)
    options = json.dumps({"previous_invoice_hash": previous_invoice_hash,
                          "evaluated_at": evaluated_at})
    return _call(_native.Xml.validate_zatca, xml, options)


def validate_zatca(xml: str, *, previous_invoice_hash: Optional[str] = None,
                   evaluated_at: Optional[_DateTimeIn] = None) -> ZatcaReport:
    """Run the full local ZATCA validation profile and return a :class:`ZatcaReport`.

    The report covers rejection and incomplete coverage too: check ``is_valid``.
    Missing predecessor context (``previous_invoice_hash``) makes ``is_complete``
    false. ``evaluated_at`` takes an aware ``datetime`` or RFC 3339 text, in any
    time zone; the default is now. Execution failures raise ``FatooraError``
    with the partial report (as a ``dict``) in ``error.details['report']``. Local
    integrity does not establish certificate issuer trust or remote acceptance.
    """
    return ZatcaReport._from_native(_validate_zatca_native(xml, previous_invoice_hash, evaluated_at))


def validate_xml(xml: str) -> bool:
    """Validate the invoice against the bundled UBL XSD; ``True`` or raises."""
    return _call(_native.Xml.validate, xml)


def begin_signing_xml(xml: str, certificate: Certificate) -> PendingXmlSignature:
    """Prepare invoice XML for an external signer (HSM, KMS, ...).

    Sign ``pending.prehash`` as-is, then call ``finish_der`` or ``finish_raw`` for the signed XML.
    """
    return PendingXmlSignature._wrap(_call(_native.Xml.begin_signing, xml, certificate))


def begin_signing_xml_at(xml: str, certificate: Certificate, signing_time: _DateTimeIn) -> PendingXmlSignature:
    """``begin_signing_xml`` at a time that you give: see ``FinalizedInvoice.sign_at``."""
    return PendingXmlSignature._wrap(
        _call(_native.Xml.begin_signing_at, xml, certificate, _signing_time_text(signing_time)))


def compute_invoice_hash(xml: str) -> str:
    """Calculate the base64 invoice hash of invoice XML, signed or not.

    The next invoice needs it as its ``previous_invoice_hash``. It is not a checksum of the text:
    the signature and the QR code are left out. This does not check the signature or the hash
    inside the invoice; ``SignedInvoice.from_xml`` does.
    """
    return _call(_native.Xml.compute_invoice_hash, xml)


def hash_xml(xml: str) -> str:
    """Deprecated: renamed to ``compute_invoice_hash``."""
    _renamed("hash_xml()", "compute_invoice_hash()")
    return compute_invoice_hash(xml)
