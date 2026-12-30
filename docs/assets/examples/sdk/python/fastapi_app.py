"""Issue signed ZATCA simplified invoices from a FastAPI endpoint."""
from datetime import datetime, timezone
from decimal import Decimal
from pathlib import Path
from threading import Lock
from uuid import uuid4

from fastapi import FastAPI, HTTPException
from pydantic import BaseModel

from fatoora import (
    Address, ChainPosition, FatooraError, InvoiceBuilder, InvoiceSigner,
    InvoiceSubType, InvoiceTypeKind, IssuanceValidationError, PaymentMeans,
    VatCategory,
)

app = FastAPI()

# Load the certificate and key once, not per request.
signer = InvoiceSigner.from_pem(Path("certificate.pem").read_text(),
                                Path("private-key.pem").read_text())
seller_address = Address("SA", "Riyadh", "King Fahd Road", "1234", "12222",
                         additional_number="5678", district="Olaya")

# The counter and hash of the last invoice of this device. Keep them in your
# database and update them in the same transaction that stores the invoice.
chain_lock = Lock()
last: tuple[int, str] | None = None


class Line(BaseModel):
    description: str
    quantity: Decimal
    unit_price: Decimal


class Sale(BaseModel):
    invoice_id: str
    lines: list[Line]


@app.post("/invoices")
def issue_invoice(sale: Sale):  # FastAPI runs a plain `def` in a thread.
    global last
    with chain_lock:
        position = (
            ChainPosition.after(*last) if last else ChainPosition.first()
        )
        builder = InvoiceBuilder(
            InvoiceTypeKind.TAX, InvoiceSubType.SIMPLIFIED,
            id=sale.invoice_id,
            uuid=uuid4(),
            issue_datetime=datetime.now(timezone.utc),
            currency="SAR",
            chain_position=position,
        )
        builder.set_seller(
            "Example Store", address=seller_address, vat_id="399999999900003",
            other_id="7003339333", other_id_scheme="CRN",
        )
        builder.add_payment_means(PaymentMeans("10"))
        try:
            for line in sale.lines:
                builder.add_line_item(
                    description=line.description, quantity=line.quantity,
                    unit_code="PCE", unit_price=line.unit_price,
                    vat_rate="15", vat_category=VatCategory.STANDARD,
                )
            signed = builder.build().sign(signer)
            # An invoice that fails here was not issued, so the next
            # one can take its place.
            signed.validate_for_issuance(position)
        except IssuanceValidationError as error:
            raise HTTPException(
                422, [f"{f.code}: {f.message}" for f in error.findings]
            )
        except FatooraError as error:
            raise HTTPException(422, {
                "code": error.code, "message": error.message,
                "details": error.details,
            })
        last = (position.invoice_counter, signed.invoice_hash)

    return {
        "uuid": signed.uuid,
        "invoice_hash": signed.invoice_hash,
        "qr_code": signed.qr_code,  # Text to draw as the receipt's QR code.
        "payable": str(signed.totals.payable_amount),
        "xml": signed.xml,  # Report this to ZATCA within 24 hours.
    }
