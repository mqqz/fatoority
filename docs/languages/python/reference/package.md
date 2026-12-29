---
title: Python Package Reference
description: How the fatoority Python package works. Supported versions, Python types, closing objects, invoice dataclasses, and the asyncio client.
---

# Python package

The package is `fatoority`, and you import it as `fatoora`. It has wheels for CPython 3.10 to
3.14. Python 3.14 needs fatoority 0.9.

## Values

| Value | Python type |
| --- | --- |
| Amount, quantity or rate, as input | `Decimal`, `str` or `int`. A `float` is an error, because it cannot hold most amounts exactly. |
| Amount, quantity or rate, as output | `Decimal` |
| Date and time | `datetime` with a time zone, or `"YYYY-MM-DDTHH:MM:SSZ"`. You get a `datetime` with a time zone back. |
| Date | `date` or `"YYYY-MM-DD"`. You get a `date` back. |
| UUID | `uuid.UUID` or `str`. You get a `str` back. |
| Bytes | `bytes` |
| Optional value | `None` when it is missing. An empty string is not missing. |
| Invoice counter | `int`, from 0 to 2^64 - 1 |

A `Decimal` made from a `float` keeps the error of the `float`. Use `Decimal("0.3333")`. See
[Numbers](numbers.md).

Anything you only read is a property, such as `invoice.id` or `response.outcome`. Anything that
calculates or changes something is a method, such as `invoice.compute_invoice_hash()`.

### Choices

These are `IntEnum` classes:

| Enum | Members |
| --- | --- |
| `Environment` | `NON_PRODUCTION`, `SIMULATION`, `PRODUCTION` |
| `InvoiceTypeKind` | `TAX`, `PREPAYMENT`, `CREDIT_NOTE`, `DEBIT_NOTE` |
| `InvoiceSubType` | `STANDARD`, `SIMPLIFIED` |
| `VatCategory` | `EXEMPT`, `STANDARD`, `ZERO`, `OUT_OF_SCOPE` |
| `InvoiceFlag` | `THIRD_PARTY`, `NOMINAL`, `EXPORT`, `SUMMARY`, `SELF_BILLED` |
| `InvoiceOutcome` | `ACCEPTED`, `REJECTED`, `DUPLICATE`, `UNKNOWN` |
| `InvoiceOperation` | `REPORTING`, `CLEARANCE`, `COMPLIANCE`, `STANDARD_REPORTING` |

The statuses in a ZATCA response are `str` enums, so
`response.reporting_status == "REPORTED"` works:

| Enum | Members |
| --- | --- |
| `ReportingStatus` | `REPORTED`, `NOT_REPORTED` |
| `ClearanceStatus` | `CLEARED`, `NOT_CLEARED` |
| `ValidationStatus` | `PASS`, `WARNING`, `ERROR` |
| `MessageType` | `INFO`, `WARNING`, `ERROR` |

A status this version does not know has the name `"OTHER"`, and its value is ZATCA's text.

## Closing objects

Keys, signers, invoices, credentials, clients and responses hold memory outside Python. Close
them with `with` or `close()`:

```python
with SigningKey.generate() as key:
    private_key_pem = key.to_pem()
```

Closing twice is safe. Using a closed object raises `InvalidInputError`. An object that you got
from another one, such as `response.validation_results`, stays open when you close the first
one. Text, bytes, numbers and dataclasses need no closing.

`builder.build()` and `invoice.sign(signer)` use up the builder and the invoice, even when they
fail. To try again, start with a new one.

You can share an object between threads. Calls on the same object wait for each other.

## Invoice dataclasses

What you read from an invoice is a frozen dataclass. You can compare them with `==`, copy them
with `dataclasses.replace`, and pass them to a builder:

| Class | Fields |
| --- | --- |
| `Party` | `name`, `address=None`, `vat_id=None`, `identifiers=()` |
| `Identifier` | `value`, `scheme=None` |
| `Address` | `country_code`, `city`, `street`, `building_number`, `postal_code`, `additional_street=None`, `additional_number=None`, `district=None`, `province=None`. `"SA"` reads back as `"SAU"`. |
| `InvoiceNote` | `text`, `language_id=None`. `language` is `"en"` unless you set it. |
| `OriginalInvoiceRef` | `id`, `uuid=None`, `issue_date=None`, `issue_time=None`, `document_type_code=None` |
| `PaymentMeans` | `code`, `instruction_notes=()`, `account_identifier=None`, `payment_terms=None` |
| `Adjustment` | `amount`, `reason=None`, `reason_code=None`, or `Adjustment.percent_of(base, percent, ...)` |
| `InvoiceLineItem` | As input, `total_amount` and `vat_amount` are optional: calculated when `None`. A given `total_amount` must be within 0.01 of the calculation; a given `vat_amount` is kept and not compared, but must be zero in a category other than standard. Pass the amounts and the rate by keyword. |

```python
from fatoora import Adjustment, FinalizedInvoice, InvoiceBuilder, InvoiceLineItem, VatCategory

parsed = FinalizedInvoice.from_file("invoice.xml")
print(parsed.seller.name, parsed.seller.vat_id.value, parsed.seller.address.city)

line = InvoiceLineItem("Notebook", "PCE", quantity=2, unit_price="50", vat_rate=15,
                       vat_category=VatCategory.STANDARD,
                       adjustments=(Adjustment(10, reason="Volume discount"),))
builder = InvoiceBuilder(parsed.invoice_type_kind, parsed.invoice_sub_type,
                         seller=parsed.seller, buyer=parsed.buyer)
builder.add_item(line)
builder.add_charge(Adjustment.percent_of(90, 5, reason="Delivery"), VatCategory.STANDARD, 15)
```

`set_seller` and `set_buyer` take a `Party`, or a name with the other fields as keyword
arguments. The setters of a builder return the builder, so you can chain them.

## Timeouts

`ZatcaClient(config, timeout=30)` limits each request to 30 seconds. `timeout` can also be a
`timedelta`. It has to be more than zero and at most about 49.7 days, and a request that takes
longer raises `NetworkError`. The default is 60 seconds. For a proxy, your own test server and more, see
[client settings](api-client.md#client-settings).

## Asynchronous client

`AsyncZatcaClient` has the same methods as `ZatcaClient`, as coroutines. It sends the requests
with [httpx](https://www.python-httpx.org/), so install the `async` extra:

```sh
python -m pip install "fatoority[async]"
```

```python
from fatoora import AsyncZatcaClient, Config, Environment

async def report(invoice, pcsid):
    async with AsyncZatcaClient(Config(Environment.SIMULATION), timeout=30) as client:
        response = await client.report_simplified_invoice(invoice, pcsid)
    response.ensure_accepted()
    return response
```

- The settings are those of `ZatcaClient`: `timeout`, `connect_timeout`, `max_response_bytes`, `endpoint`,
  `proxy` and `disable_sandbox_clearance`. You can also cancel a call, for example with `asyncio.wait_for`.
- To set TLS options or your own connection pool, pass an `httpx.AsyncClient` as `http_client`. You
  close it yourself. It decides about proxies and connecting, so set those there. `proxy` or
  `connect_timeout` together with `http_client` raises `ValueError`. Its own timeouts count too.
- Without `async with`, call `await client.aclose()` at the end.
- To store ZATCA's responses, prepare the request, `await client.send(request)`, and
  [decode the response yourself](stored-responses.md#send).
- Redirects are never followed, even if your `httpx.AsyncClient` allows them.
- When a request fails, `error.__cause__` is the exception from httpx.
