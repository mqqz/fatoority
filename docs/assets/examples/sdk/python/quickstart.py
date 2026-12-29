"""Build, sign and validate a ZATCA Phase 2 simplified invoice, offline."""
from datetime import datetime, timezone
from pathlib import Path
from uuid import uuid4

from fatoora import (
    Address, ChainPosition, FatooraError, InvoiceBuilder, InvoiceSigner,
    InvoiceSubType, InvoiceTypeKind, IssuanceValidationError, PaymentMeans,
    VatCategory,
)


def main() -> None:
    # The place of this invoice in the chain of the device. After the first
    # one, store the counter and hash of each invoice, and use
    # ChainPosition.after(counter, hash).
    position = ChainPosition.first()

    # 1. Build the invoice. Totals and VAT are calculated for you.
    invoice = (
        InvoiceBuilder(
            InvoiceTypeKind.TAX, InvoiceSubType.SIMPLIFIED,
            id="INV-1001",
            uuid=uuid4(),
            issue_datetime=datetime.now(timezone.utc),
            currency="SAR",
            chain_position=position,
        )
        .set_seller(
            "Example Store",
            address=Address("SA", "Riyadh", "King Fahd Road", "1234", "12222",
                            additional_number="5678", district="Olaya"),
            vat_id="399999999900003",
            other_id="7003339333", other_id_scheme="CRN",
        )
        .add_payment_means(PaymentMeans("10"))  # 10 = cash
        .add_line_item(
            description="Notebook", quantity="2", unit_code="PCE",
            unit_price="50", vat_rate="15",
            vat_category=VatCategory.STANDARD,
        )
        .build()
    )
    totals = invoice.totals
    print(f"Net: {totals.line_extension} SAR, VAT: {totals.tax_amount} SAR, "
          f"payable: {totals.payable_amount} SAR")

    # 2. Sign it. This adds the cryptographic stamp, the
    # invoice hash and the QR code.
    signer = InvoiceSigner.from_pem(Path("certificate.pem").read_text(),
                                    Path("private-key.pem").read_text())
    signed = invoice.sign(signer)
    print("Invoice hash:", signed.invoice_hash)
    print("QR payload:", signed.qr_code[:32] + "...")

    # 3. Validate locally: UBL schema, ZATCA business rules, signature, QR,
    # hash chain and certificate.
    try:
        validated = signed.validate_for_issuance(position)
    except IssuanceValidationError as error:
        for finding in error.findings:
            severity = finding.severity.value
            print(f"{severity}: {finding.code} {finding.message}")
        raise SystemExit("Local ZATCA validation failed; nothing was saved")
    for warning in validated.warnings:
        print(f"Warning: {warning.code} {warning.message}")
    print("Local ZATCA validation: passed")

    Path("signed.xml").write_bytes(validated.invoice.xml.encode())
    print("Saved signed.xml")


if __name__ == "__main__":
    try:
        main()
    except FatooraError as error:
        name = type(error).__name__
        raise SystemExit(f"{name} (code {error.code}): {error.message}")
