---
title: ZATCA E-Invoicing in FastAPI and Django
description: Issue signed ZATCA Phase 2 invoices from a FastAPI endpoint or a Django view, with a safe invoice counter and hash chain.
---

# FastAPI and Django

Issue a signed invoice from a web request. In both frameworks:

- create the `InvoiceSigner` **once**, when the application starts
- lock the device while you issue an invoice, so two requests cannot get the same counter

Start with [a project](../index.md#set-up-a-project) that has the two practice files in it.

## FastAPI

```sh
pip install fastapi uvicorn
```

Save this as `fastapi_app.py` ([download](/assets/examples/sdk/python/fastapi_app.py)):

```python
--8<-- "docs/assets/examples/sdk/python/fastapi_app.py"
```

Run it and create an invoice:

```sh
uvicorn fastapi_app:app
```

```sh
curl -X POST localhost:8000/invoices -H 'content-type: application/json' \
  -d '{"invoice_id": "INV-1", "lines": [{"description": "Notebook", "quantity": "2", "unit_price": "50"}]}'
```

The answer has the hash, the QR code, the total of 115 and the signed XML. Wrong data gets
status 422 and a message that names the field.

The endpoint is a plain `def`, because signing is CPU work. FastAPI runs it in a
thread, so other requests are not held up. To call ZATCA from `async` code, use the
[asynchronous client](../reference/package.md#asynchronous-client).

This example keeps the counter in memory. Use a database, as below, before you rely on it.

## Django

Keep the counter and the last hash on a model, and lock its row:

```python
from django.db import transaction
from fatoora import validate_zatca

from .models import Device, IssuedInvoice
from .zatca import build_invoice, signer   # Your InvoiceBuilder code and InvoiceSigner.


def issue_invoice(device_id, sale):
    with transaction.atomic():
        device = Device.objects.select_for_update().get(pk=device_id)
        invoice = build_invoice(sale, counter=device.invoice_counter + 1,
                                previous_hash=device.previous_invoice_hash)
        signed = invoice.sign(signer)
        report = validate_zatca(signed.xml, previous_invoice_hash=device.previous_invoice_hash)
        if not report.is_valid:
            raise ValueError([f"{f.code}: {f.message}" for f in report.errors])
        device.invoice_counter += 1
        device.previous_invoice_hash = signed.embedded_invoice_hash
        device.save()
        return IssuedInvoice.objects.create(
            device=device, uuid=signed.uuid, invoice_hash=signed.embedded_invoice_hash,
            qr_code=signed.qr_code, xml=signed.xml,
        )
```

Send the invoice to ZATCA later, from a Celery task or another queue, so a slow
network does not slow down the sale.

## Next

- [Report the invoice](api.md)
- [Show the QR code](qr.md)
- [Go live](go-live.md)
