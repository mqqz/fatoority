"""Issue signed ZATCA simplified invoices from a FastAPI endpoint."""
from datetime import datetime, timezone
from decimal import Decimal
from pathlib import Path
from threading import Lock
from uuid import uuid4

from fastapi import FastAPI, HTTPException
from pydantic import BaseModel

from fatoora import (Address, FatooraError, InvoiceBuilder, InvoiceSigner, InvoiceSubType,
                     InvoiceTypeKind, PaymentMeans, VatCategory, validate_zatca)

app = FastAPI()

# Load the certificate and key once, not per request.
signer = InvoiceSigner.from_pem(Path("certificate.pem").read_text(),
                                Path("private-key.pem").read_text())
seller_address = Address("SA", "Riyadh", "King Fahd Road", "1234", "12222",
                         additional_number="5678", district="Olaya")

# The counter and previous hash form a chain per device. Keep them in your
# database and update them in the same transaction that stores the invoice.
chain_lock = Lock()
chain = {
    "counter": 0,
    "previous_hash": "NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==",
}


class Line(BaseModel):
    description: str
    quantity: Decimal
    unit_price: Decimal


class Sale(BaseModel):
    invoice_id: str
    lines: list[Line]


@app.post("/invoices")
def issue_invoice(sale: Sale):  # A sync endpoint: FastAPI runs it in a worker thread.
    with chain_lock:
        builder = InvoiceBuilder(
            InvoiceTypeKind.TAX, InvoiceSubType.SIMPLIFIED,
            id=sale.invoice_id,
            uuid=uuid4(),
            issue_datetime=datetime.now(timezone.utc),
            currency="SAR",
            previous_invoice_hash=chain["previous_hash"],
            invoice_counter=chain["counter"] + 1,
            vat_category=VatCategory.STANDARD,
        )
        builder.set_seller("Example Store", address=seller_address, vat_id="399999999900003",
                           other_id="7003339333", other_id_scheme="CRN")
        builder.add_payment_means(PaymentMeans("10"))
        try:
            for line in sale.lines:
                builder.add_line_item(description=line.description, quantity=line.quantity,
                                      unit_code="PCE", unit_price=line.unit_price,
                                      vat_rate="15", vat_category=VatCategory.STANDARD)
            signed = builder.build().sign(signer)
            report = validate_zatca(signed.xml, previous_invoice_hash=chain["previous_hash"])
        except FatooraError as error:
            raise HTTPException(422, {"code": error.code, "message": error.message,
                                      "details": error.details})
        if not report.is_valid:
            raise HTTPException(422, [f"{f.code}: {f.message}" for f in report.errors])
        chain["counter"] += 1
        chain["previous_hash"] = signed.invoice_hash

    return {
        "uuid": signed.uuid,
        "invoice_hash": signed.invoice_hash,
        "qr_code": signed.qr_code,   # Render this base64 text as the receipt's QR code.
        "payable": str(signed.totals.payable_amount),
        "xml": signed.xml,           # Report this to ZATCA within 24 hours.
    }
