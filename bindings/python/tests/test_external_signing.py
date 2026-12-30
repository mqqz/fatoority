"""Two-phase signing for keys held in an HSM or KMS."""
from datetime import datetime, timedelta, timezone
from pathlib import Path
import base64
import hashlib

import pytest

from fatoora import (
    Certificate,
    ComplianceCsid,
    CsrProperties,
    Environment,
    FinalizedInvoice,
    InvalidInputError,
    InvoiceSigner,
    PendingCsrSignature,
    PendingInvoiceSignature,
    PendingXmlSignature,
    ProductionCsid,
    PublicKey,
    SignedInvoice,
    SigningKey,
    begin_signing_xml,
    begin_signing_xml_at,
    compute_invoice_hash,
)

ROOT = Path(__file__).resolve().parents[3] / "fatoora-core/tests/fixtures"
CERT = (ROOT / "sdk-parity/credentials/certificate.der").read_bytes()
KEY = (ROOT / "sdk-parity/credentials/private-key.der").read_bytes()
TOKEN = (ROOT / "certs/zatca_cert_b64.txt").read_text().strip()
XML = (ROOT / "sdk-parity/cases/simplified-invoice/input.xml").read_text()
PROPERTIES = (ROOT / "csr-configs/csr-config-example-EN.properties").read_text()


def _signature(signed) -> bytes:
    # Deterministic ECDSA: the software signature is what an HSM with the key returns.
    return base64.b64decode(signed.signature)


def _raw(der: bytes) -> bytes:
    def integer(offset):
        length = der[offset + 1]
        value = der[offset + 2:offset + 2 + length].lstrip(b"\0").rjust(32, b"\0")
        return value, offset + 2 + length

    r, offset = integer(2)
    return r + integer(offset)[0]


def test_certificate_metadata_and_encodings():
    certificate = Certificate.from_der(CERT)
    assert certificate.to_der() == CERT
    assert Certificate.from_pem(certificate.to_pem()).to_der() == CERT
    assert "PRZEINVOICESCA4-CA" in certificate.issuer
    assert certificate.subject.startswith("CN=TST-")
    assert certificate.serial_number.isdigit()
    assert certificate.not_after == datetime(2029, 1, 9, 9, 19, 30, tzinfo=timezone.utc)
    assert certificate.not_before < certificate.not_after
    assert certificate.vat_number == "399999999900003"
    assert certificate.invoice_types == "1100"
    assert certificate.permits_standard_invoices and certificate.permits_simplified_invoices
    assert "subject=" in repr(certificate)
    with pytest.raises(InvalidInputError):
        Certificate.from_der(b"junk")


def test_signer_construction_validates_the_key_pair():
    certificate = Certificate.from_der(CERT)
    signer = InvoiceSigner(certificate, SigningKey.from_der(KEY))
    assert signer.certificate.to_der() == CERT
    with pytest.raises(InvalidInputError, match="does not match"):
        InvoiceSigner(certificate, SigningKey.generate())


@pytest.mark.parametrize("cls", [ComplianceCsid, ProductionCsid])
def test_credentials_give_the_signing_certificate(cls):
    credentials = cls(Environment.NON_PRODUCTION, token=TOKEN, secret="secret")
    certificate = credentials.certificate
    credentials.close()
    assert certificate.to_der() == CERT == Certificate.from_binary_security_token(TOKEN).to_der()
    invoice = FinalizedInvoice.from_xml(XML).sign(InvoiceSigner(certificate, SigningKey.from_der(KEY)))
    assert invoice.serial == certificate.serial_number
    with pytest.raises(InvalidInputError, match="does not match"):
        InvoiceSigner(certificate, SigningKey.generate())


@pytest.mark.parametrize("token,details", [
    ("opaque-token", {"type": "binary_security_token", "reason": "invalid_base64"}),
    (base64.b64encode(CERT).decode(), {"type": "binary_security_token", "reason": "invalid_nested_base64"}),
])
def test_bad_tokens_are_errors_without_the_token(token, details):
    credentials = ProductionCsid(Environment.NON_PRODUCTION, token=token, secret="test-secret")
    for read in (lambda: credentials.certificate, lambda: Certificate.from_binary_security_token(token)):
        with pytest.raises(InvalidInputError) as caught:
            read()
        assert caught.value.details == details
        assert token not in str(caught.value) and "test-secret" not in str(caught.value)


def test_xml_two_phase_matches_software_signing_and_consumes():
    certificate = Certificate.from_der(CERT)
    software = FinalizedInvoice.from_xml(XML).sign(InvoiceSigner.from_der(CERT, KEY))
    pending = begin_signing_xml(XML, certificate)
    assert isinstance(pending, PendingXmlSignature)
    prehash = pending.prehash
    assert isinstance(prehash, bytes) and len(prehash) == 32
    assert prehash == hashlib.sha256(base64.b64decode(compute_invoice_hash(XML))).digest()
    # Two signings differ only in the time. The QR code has the hash, signature and key.
    assert SignedInvoice.from_xml(pending.finish_der(_signature(software))).qr_code == software.qr_code
    with pytest.raises(InvalidInputError, match="consumed"):
        pending.finish_der(_signature(software))
    assert pending.prehash == prehash


def test_invoice_two_phase_raw_and_retry():
    certificate = Certificate.from_der(CERT)
    software = FinalizedInvoice.from_xml(XML).sign(InvoiceSigner.from_der(CERT, KEY))
    invoice = FinalizedInvoice.from_xml(XML)
    pending = invoice.begin_signing(certificate)
    assert isinstance(pending, PendingInvoiceSignature)
    with pytest.raises(InvalidInputError, match="64 bytes"):
        pending.finish_raw(b"short")
    retry = invoice.begin_signing(certificate)  # the invoice stays usable
    assert retry.finish_raw(_raw(_signature(software))).qr_code == software.qr_code
    with pytest.raises(InvalidInputError, match="without hashing it again"):
        invoice.begin_signing(certificate).finish_der(_wrong_signature())


def _wrong_signature() -> bytes:
    """A valid DER signature by the fixture key over different bytes."""
    other = (ROOT / "sdk-parity/cases/standard-invoice/input.xml").read_text()
    return _signature(FinalizedInvoice.from_xml(other).sign(InvoiceSigner.from_der(CERT, KEY)))


def _tlv(der: bytes, offset: int) -> tuple[int, int]:
    """Return (content start, end) of the DER element at ``offset``."""
    length = der[offset + 1]
    start = offset + 2
    if length & 0x80:
        count = length & 0x7F
        length = int.from_bytes(der[start:start + count], "big")
        start += count
    return start, start + length


def test_csr_two_phase_from_a_public_key():
    properties = CsrProperties.from_str(PROPERTIES)
    expected = properties.build(SigningKey.from_der(KEY), Environment.PRODUCTION).to_der()
    # CertificationRequest = SEQUENCE { info, algorithm, BIT STRING signature }.
    body, _ = _tlv(expected, 0)
    _, info_end = _tlv(expected, body)
    _, algorithm_end = _tlv(expected, info_end)
    signature_start, signature_end = _tlv(expected, algorithm_end)
    signature = expected[signature_start + 1:signature_end]  # skip the unused-bits byte

    pending = properties.begin_signing(PublicKey.from_spki_pem(_spki_pem()), Environment.PRODUCTION)
    assert isinstance(pending, PendingCsrSignature)
    assert pending.prehash == hashlib.sha256(expected[body:info_end]).digest()
    assert pending.finish_der(signature).to_der() == expected
    with pytest.raises(InvalidInputError, match="consumed"):
        pending.finish_raw(_raw(signature))
    retry = properties.begin_signing(PublicKey.from_spki_pem(_spki_pem()), Environment.PRODUCTION)
    assert retry.finish_raw(_raw(signature)).to_der() == expected


def _spki_pem() -> str:
    der = SigningKey.from_der(KEY).to_der()
    # PKCS#8 for secp256k1 ends with the 65-byte uncompressed public point.
    point = der[-65:]
    spki = bytes.fromhex("3056301006072a8648ce3d020106052b8104000a034200") + point
    body = base64.b64encode(spki).decode()
    lines = "\n".join(body[i:i + 64] for i in range(0, len(body), 64))
    return f"-----BEGIN PUBLIC KEY-----\n{lines}\n-----END PUBLIC KEY-----\n"


def test_public_key_encodings():
    point = SigningKey.from_der(KEY).to_der()[-65:]
    assert PublicKey.from_sec1(point)
    assert PublicKey.from_spki_pem(_spki_pem())
    with pytest.raises(InvalidInputError):
        PublicKey.from_sec1(point[:10])
    with pytest.raises(InvalidInputError):
        PublicKey.from_spki_der(b"junk")


def test_certificate_public_key_reads_in_every_encoding():
    certificate = Certificate.from_der(CERT)
    key = certificate.public_key
    certificate.close()
    assert key.to_sec1() == KEY[-65:]
    assert key.to_spki_pem() == _spki_pem()
    der = key.to_spki_der()
    for read_back in (PublicKey.from_spki_der(der), PublicKey.from_spki_pem(key.to_spki_pem()),
                      PublicKey.from_sec1(key.to_sec1())):
        assert read_back.to_spki_der() == der
        assert read_back == key and len({read_back, key}) == 1
    other = PublicKey.from_sec1(SigningKey.generate().to_der()[-65:])
    assert key != other and key != der
    # A signed invoice states the same key as Base64 text.
    signed = FinalizedInvoice.from_xml(XML).sign(InvoiceSigner.from_der(CERT, KEY))
    assert signed.public_key == base64.b64encode(der).decode()


@pytest.mark.parametrize("create", [
    lambda: Certificate.from_der(CERT).public_key,
    lambda: PublicKey.from_sec1(KEY[-65:]),
    lambda: PublicKey.from_spki_pem(_spki_pem()),
    lambda: PublicKey.from_spki_der(Certificate.from_der(CERT).public_key.to_spki_der()),
])
def test_closed_public_keys_keep_their_equality_and_hash(create):
    other = PublicKey.from_sec1(SigningKey.generate().to_der()[-65:])
    seen, keys = {other}, [other]
    with create() as key:  # not compared before it is closed
        keys.append(key)
    key.close()
    seen.add(key)
    with create() as hashed:
        seen.add(hashed)
    other.close()
    assert seen == {key, other} and len(seen) == 2
    assert create() in seen and create() in keys and keys.index(create()) == 1
    assert key == create() and key != other and hash(key) == hash(create())
    with pytest.raises(InvalidInputError, match="closed"):
        key.to_sec1()


def test_certificate_with_another_kind_of_key_still_parses():
    certificate = Certificate.from_pem((ROOT / "certs/synthetic_p256.pem").read_text())
    assert certificate.subject == "CN=Synthetic P-256"
    with pytest.raises(InvalidInputError) as caught:
        certificate.public_key
    assert caught.value.details["type"] == "unsupported_key"


def test_signing_at_a_time_uses_that_time():
    """Issue 164: the caller gives the time, so two signings are the same."""
    signer = InvoiceSigner.from_der(CERT, KEY)
    at = datetime(2026, 12, 23, 12, 0, 0, tzinfo=timezone(timedelta(hours=3)))
    signed = signer.sign_xml_at(XML, at)
    assert SignedInvoice.from_xml(signed).signing_time == at
    assert "2026-12-23T09:00:00" in signed
    assert signer.sign_xml_at(XML, "2026-12-23T09:00:00Z") == signed
    assert signer.sign_xml_at(XML, at + timedelta(seconds=1)) != signed

    invoice = FinalizedInvoice.from_xml(XML)
    pending = invoice.begin_signing_at(signer.certificate, at)
    assert pending.prehash == invoice.begin_signing_at(signer.certificate, at).prehash
    assert pending.prehash == begin_signing_xml_at(invoice.xml, signer.certificate, at).prehash
    by_signer = invoice.sign_at(signer, at)
    assert by_signer.signing_time == at
    assert pending.finish_der(_signature(by_signer)).xml == by_signer.xml
    # It used up the invoice, like sign.
    with pytest.raises(Exception):
        invoice.sign_at(signer, at)

    # The invoice states whole seconds, but the certificate is checked at the exact time.
    assert signer.sign_xml_at(XML, at + timedelta(microseconds=999_999)) == signed
    end = signer.certificate.not_after
    late = end + timedelta(microseconds=1)
    assert SignedInvoice.from_xml(signer.sign_xml_at(XML, end)).signing_time == end
    for sign in (lambda: signer.sign_xml_at(XML, late),
                 lambda: FinalizedInvoice.from_xml(XML).sign_at(signer, late),
                 lambda: FinalizedInvoice.from_xml(XML).begin_signing_at(signer.certificate, late),
                 lambda: begin_signing_xml_at(XML, signer.certificate, late)):
        with pytest.raises(InvalidInputError, match="expired"):
            sign()

    # The certificate is not valid then.
    with pytest.raises(InvalidInputError):
        signer.sign_xml_at(XML, "1999-01-01T00:00:00Z")
    with pytest.raises(ValueError, match="timezone-aware"):
        signer.sign_xml_at(XML, datetime(2026, 12, 23))
    with pytest.raises(TypeError):
        signer.sign_xml_at(XML, None)
    with pytest.raises(InvalidInputError):
        signer.sign_xml_at(XML, "yesterday")
