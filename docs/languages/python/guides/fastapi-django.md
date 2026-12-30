---
title: ZATCA E-Invoicing in FastAPI and Django
description: Issue signed ZATCA Phase 2 invoices from a FastAPI endpoint or a Django view, with a safe invoice counter and hash chain.
---

# FastAPI and Django

Issue a signed invoice from a web request. In both frameworks you create the `InvoiceSigner`
once, when the application starts, and lock the device while you issue an invoice, so two
requests cannot get the same counter.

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

The response has the hash, the QR code, the total of 115 and the signed XML. Wrong data gets
status 422 and a message that names the field.

The endpoint is a plain `def`, because signing is CPU work. FastAPI runs it in a
thread, so other requests are not held up. To call ZATCA from `async` code, use the
[asynchronous client](../reference/package.md#asynchronous-client).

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
([download](/assets/examples/sdk/python/django/models.py)):

```python
--8<-- "docs/assets/examples/sdk/python/django/models.py"
```

`invoices/zatca.py` holds the signer and builds the invoice
([download](/assets/examples/sdk/python/django/zatca.py)):

```python
--8<-- "docs/assets/examples/sdk/python/django/zatca.py"
```

`invoices/issuing.py` locks the device, and saves the invoice and the new end of the chain in
one transaction ([download](/assets/examples/sdk/python/django/issuing.py)):

```python
--8<-- "docs/assets/examples/sdk/python/django/issuing.py"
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
  [sign with an HSM or KMS](external-signing.md).
- Send invoices to ZATCA from a Celery task or another queue, so a slow network does not slow
  down the sale. Send the text in `xml` as it is.
- Register each device with ZATCA by itself, with its own key. This example has one signer, so
  it is for one device.

## Next

- [Report the invoice](api.md)
- [Show the QR code](qr.md)
- [Go live](go-live.md)
