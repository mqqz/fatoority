[All types](https://docs.fatoority.com/python/reference/api/)

# InvoiceSigner

Source: https://docs.fatoority.com/python/reference/api/InvoiceSigner/

Signs invoices with a certificate and its private key.

Every constructor rejects a key that does not match the certificate. Signing rejects a certificate outside its validity period.

## Constructor

### `InvoiceSigner`

```python
InvoiceSigner(certificate: Certificate, key: SigningKey)
```

## Create

### `from_pem`

```python
from_pem(cert_pem: str, key_pem: str) -> InvoiceSigner
```

### `from_der`

```python
from_der(cert_der: bytes, key_der: bytes) -> InvoiceSigner
```

## Properties

| Property | Description |
| --- | --- |
| `certificate: Certificate` | The signing certificate. |

## Methods

### `close`

```python
close() -> None
```

Release the native object. Safe to call twice; `with` calls it for you.

### `sign_xml`

```python
sign_xml(xml: str) -> str
```

### `sign_xml_at`

```python
sign_xml_at(xml: str, signing_time: datetime | str) -> str
```

`sign_xml` at a time that you give instead of the time of the system clock.

For an application that decides with another clock, such as its database, and for tests. `signing_time` is an aware `datetime` or RFC 3339 text. The certificate must be valid then, and it is the signing time in the invoice, which states it in UTC and whole seconds.
