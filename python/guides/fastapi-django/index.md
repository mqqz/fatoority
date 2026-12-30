# FastAPI and Django

Source: https://docs.fatoority.com/python/guides/fastapi-django/

Issue a signed invoice from a web request. In both frameworks you create the `InvoiceSigner`
once, when the application starts, and lock the device while you issue an invoice, so two
requests cannot get the same counter.

Start with [a project](https://docs.fatoority.com/python/#set-up-a-project) that has the two practice files in it.

## FastAPI

```sh
pip install fastapi uvicorn
```

Save this as `fastapi_app.py` ([download](https://docs.fatoority.com/assets/examples/sdk/python/fastapi_app.py)):

```python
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

```

Run it and create an invoice:

```sh
uvicorn fastapi_app:app
```

```sh
curl -X POST localhost:8000/invoices -H 'content-type: application/json' \
  -d '{"invoice_id": "INV-1", "lines": [{"description": "Notebook", "quantity": "2", "unit_price": "50"}]}'
```

The response has the hash, the QR code, the total of 115 and the signed XML. Wrong data gets
status 422 and a message that names the field.

The endpoint is a plain `def`, because signing is CPU work. FastAPI runs it in a
thread, so other requests are not held up. To call ZATCA from `async` code, use the
[asynchronous client](https://docs.fatoority.com/python/reference/package/#asynchronous-client).

This example keeps the counter in memory, so a restart begins a second chain, and so does
every extra worker process. Before you rely on it, keep the chain in a database, as in the
Django example below.

## Django

This example is an app named `invoices`, with the chain in the database:

```sh
pip install django
django-admin startproject shop .
python manage.py startapp invoices
```

Add the app and the paths of the two files to `shop/settings.py`:

```python
import os

INSTALLED_APPS += ["invoices"]
ZATCA_CERT_PATH = os.environ.get("ZATCA_CERT_PATH", "certificate.pem")
ZATCA_KEY_PATH = os.environ.get("ZATCA_KEY_PATH", "private-key.pem")
```

`invoices/models.py` has the devices and their invoices
([download](https://docs.fatoority.com/assets/examples/sdk/python/django/models.py)):

```python
"""Devices with their place in the invoice chain, and the invoices they issue."""
from django.db import models

class Device(models.Model):
    name = models.CharField(max_length=100, unique=True)
    # The counter and hash of the last invoice. No invoice yet: 0 and "".
    last_counter = models.PositiveBigIntegerField(default=0)
    last_hash = models.CharField(max_length=44, blank=True)

class IssuedInvoice(models.Model):
    device = models.ForeignKey(Device, on_delete=models.PROTECT)
    counter = models.PositiveBigIntegerField()
    invoice_id = models.CharField(max_length=100, unique=True)
    uuid = models.UUIDField(unique=True)
    invoice_hash = models.CharField(max_length=44)
    qr_code = models.TextField()  # Text to draw as the receipt's QR code.
    xml = models.TextField()  # Send exactly this text to ZATCA.
    reported_at = models.DateTimeField(null=True)

    class Meta:
        constraints = [
            models.UniqueConstraint(
                fields=["device", "counter"], name="one_invoice_per_counter"
            ),
        ]

```

`invoices/zatca.py` holds the signer and builds the invoice
([download](https://docs.fatoority.com/assets/examples/sdk/python/django/zatca.py)):

```python
"""The signer, and how a sale becomes an invoice."""
from datetime import datetime, timezone
from pathlib import Path
from uuid import uuid4

from django.conf import settings
from fatoora import (
    Address, InvoiceBuilder, InvoiceSigner, InvoiceSubType, InvoiceTypeKind,
    PaymentMeans, VatCategory,
)

# Django imports this module once per process, so the key loads once.
signer = InvoiceSigner.from_pem(
    Path(settings.ZATCA_CERT_PATH).read_text(),
    Path(settings.ZATCA_KEY_PATH).read_text(),
)
seller_address = Address(
    "SA", "Riyadh", "King Fahd Road", "1234", "12222",
    additional_number="5678", district="Olaya",
)

def build_invoice(invoice_id, lines, chain_position):
    builder = InvoiceBuilder(
        InvoiceTypeKind.TAX, InvoiceSubType.SIMPLIFIED,
        id=invoice_id,
        uuid=uuid4(),
        issue_datetime=datetime.now(timezone.utc),
        currency="SAR",
        chain_position=chain_position,
    )
    builder.set_seller(
        "Example Store", address=seller_address, vat_id="399999999900003",
        other_id="7003339333", other_id_scheme="CRN",
    )
    builder.add_payment_means(PaymentMeans("10"))  # 10 = cash
    for line in lines:
        builder.add_line_item(
            description=line["description"], quantity=line["quantity"],
            unit_code="PCE", unit_price=line["unit_price"],
            vat_rate="15", vat_category=VatCategory.STANDARD,
        )
    return builder.build()

```

`invoices/issuing.py` locks the device, and saves the invoice and the new end of the chain in
one transaction ([download](https://docs.fatoority.com/assets/examples/sdk/python/django/issuing.py)):

```python
"""Issue one invoice, and save it with the new end of the chain."""
from django.db import transaction
from fatoora import ChainPosition

from .models import Device, IssuedInvoice
from .zatca import build_invoice, signer

def issue_invoice(device_id, invoice_id, lines):
    with transaction.atomic():
        # Other requests for this device wait here until we have saved.
        device = Device.objects.select_for_update().get(pk=device_id)
        if device.last_counter:
            position = ChainPosition.after(
                device.last_counter, device.last_hash
            )
        else:
            position = ChainPosition.first()
        signed = build_invoice(invoice_id, lines, position).sign(signer)
        # Raises IssuanceValidationError, and then nothing is saved.
        signed.validate_for_issuance(position)
        device.last_counter = position.invoice_counter
        device.last_hash = signed.invoice_hash
        device.save()
        return IssuedInvoice.objects.create(
            device=device,
            counter=position.invoice_counter,
            invoice_id=invoice_id,
            uuid=signed.uuid,
            invoice_hash=signed.invoice_hash,
            qr_code=signed.qr_code,
            xml=signed.xml,
        )

```

Create the tables and open a shell:

```sh
python manage.py makemigrations invoices
python manage.py migrate
python manage.py shell
```

Then issue an invoice. This prints `1` and the hash:

```python
from invoices.issuing import issue_invoice
from invoices.models import Device

till = Device.objects.create(name="Till 1")
line = {"description": "Notebook", "quantity": "2", "unit_price": "50"}
issued = issue_invoice(till.pk, "INV-1", [line])
print(issued.counter, issued.invoice_hash)
```

Call `issue_invoice` from your view in the same way. Wrong data raises a `FatooraError`, whose
`code` and `message` you can return with status 422. Nothing is saved then, and the next invoice
takes the same place in the chain.

## Before production

- Use a database that locks rows, such as PostgreSQL or MySQL. SQLite ignores
  `select_for_update()`.
- Load the certificate and private key from a secret store, such as AWS Secrets Manager or
  HashiCorp Vault, or from files that your platform mounts. Keep them out of `settings.py`, your
  repository and your container image. If the key must not reach the application at all,
  [sign with an HSM or KMS](https://docs.fatoority.com/python/guides/external-signing/).
- Send invoices to ZATCA from a Celery task or another queue, so a slow network does not slow
  down the sale. Send the text in `xml` as it is.
- Register each device with ZATCA by itself, with its own key. This example has one signer, so
  it is for one device.

## Next

- [Report the invoice](https://docs.fatoority.com/python/guides/api/)
- [Show the QR code](https://docs.fatoority.com/python/guides/qr/)
- [Go live](https://docs.fatoority.com/python/guides/go-live/)
