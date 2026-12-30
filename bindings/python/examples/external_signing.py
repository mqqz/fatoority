import base64
from pathlib import Path

fixtures = Path(__file__).resolve().parents[3] / "fatoora-core" / "tests" / "fixtures" / "sdk-parity"
invoice_xml = (fixtures / "cases" / "simplified-invoice" / "input.xml").read_text(encoding="utf-8")
certificate_der = (fixtures / "credentials" / "certificate.der").read_bytes()

# --8<-- [start:example]
from fatoora import Certificate, begin_signing_xml


def sign_with_external_key(xml: str, certificate: Certificate, kms_sign) -> str:
    """``kms_sign`` signs the 32-byte prehash as-is (no hashing) and returns a DER
    signature, for example AWS KMS ``sign`` with ``MessageType="DIGEST"``."""
    pending = begin_signing_xml(xml, certificate)
    return pending.finish_der(kms_sign(pending.prehash))
# --8<-- [end:example]


if __name__ == "__main__":
    from fatoora import FinalizedInvoice, InvoiceSigner, SignedInvoice

    # Stand-in for an HSM holding the demonstration key: deterministic ECDSA
    # gives the same signature the software signer embeds.
    software = FinalizedInvoice.from_xml(invoice_xml).sign(
        InvoiceSigner.from_der(certificate_der, (fixtures / "credentials" / "private-key.der").read_bytes()))
    signed = sign_with_external_key(
        invoice_xml, Certificate.from_der(certificate_der), lambda prehash: base64.b64decode(software.signature))
    # Two signings differ only in the time. The QR code has the hash, signature and key.
    assert SignedInvoice.from_xml(signed).qr_code == software.qr_code
