"""Build, sign and validate a ZATCA Phase 2 simplified invoice, offline."""
from datetime import datetime, timezone
from pathlib import Path
from uuid import uuid4

from fatoora import (Address, FatooraError, InvoiceBuilder, InvoiceSigner, InvoiceSubType,
                     InvoiceTypeKind, PaymentMeans, VatCategory, validate_zatca)

# Hash of the previous invoice from this device. A device's first invoice uses
# this fixed value; afterwards, store each invoice hash and pass it to the next.
PREVIOUS_HASH = "NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ=="


def main() -> None:
    # 1. Build the invoice. Totals and VAT are calculated for you.
    invoice = (
        InvoiceBuilder(
            InvoiceTypeKind.TAX, InvoiceSubType.SIMPLIFIED,
            id="INV-1001",
            uuid=uuid4(),
            issue_datetime=datetime.now(timezone.utc),
            currency="SAR",
            previous_invoice_hash=PREVIOUS_HASH,
            invoice_counter=1,
            vat_category=VatCategory.STANDARD,
        )
        .set_seller(
            "Example Store",
            address=Address("SA", "Riyadh", "King Fahd Road", "1234", "12222",
                            additional_number="5678", district="Olaya"),
            vat_id="399999999900003", other_id="7003339333", other_id_scheme="CRN",
        )
        .add_payment_means(PaymentMeans("10"))  # 10 = cash
        .add_line_item(description="Notebook", quantity="2", unit_code="PCE",
                       unit_price="50", vat_rate="15", vat_category=VatCategory.STANDARD)
        .build()
    )
    totals = invoice.totals
    print(f"Net: {totals.line_extension} SAR, VAT: {totals.tax_amount} SAR, "
          f"payable: {totals.payable_amount} SAR")

    # 2. Sign it. This adds the cryptographic stamp, the invoice hash and the QR code.
    signer = InvoiceSigner.from_pem(Path("certificate.pem").read_text(),
                                    Path("private-key.pem").read_text())
    signed = invoice.sign(signer)
    print("Invoice hash:", signed.invoice_hash)
    print("QR payload:", signed.qr_code[:32] + "...")

    # 3. Validate locally: UBL schema, ZATCA business rules, signature, QR and hash chain.
    report = validate_zatca(signed.xml, previous_invoice_hash=PREVIOUS_HASH)
    for finding in report.findings:
        print(f"{finding.severity.value}: {finding.code} {finding.message}")
    if not report.is_valid:
        raise SystemExit("Local ZATCA validation failed; nothing was saved")
    print("Local ZATCA validation: passed")

    Path("signed.xml").write_text(signed.xml, encoding="utf-8")
    print("Saved signed.xml")


if __name__ == "__main__":
    try:
        main()
    except FatooraError as error:
        raise SystemExit(f"{type(error).__name__} (code {error.code}): {error.message}")
