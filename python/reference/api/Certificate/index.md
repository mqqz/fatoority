[All types](https://docs.fatoority.com/python/reference/api/)

# Certificate

Source: https://docs.fatoority.com/python/reference/api/Certificate/

One X.509 certificate, such as a ZATCA CSID.

## Create

### `from_pem`

```python
from_pem(pem: str) -> Certificate
```

### `from_der`

```python
from_der(der: bytes) -> Certificate
```

### `from_binary_security_token`

```python
from_binary_security_token(token: str) -> Certificate
```

Read the certificate in a stored `binary_security_token`, which ZATCA encodes in Base64 twice. Any other form is an `InvalidInputError`. With credentials, use their `certificate`.

## Properties

| Property | Description |
| --- | --- |
| `subject: str` | Subject distinguished name (RFC 4514). |
| `issuer: str` | Issuer distinguished name (RFC 4514). |
| `serial_number: str` | Serial number in decimal. |
| `not_before: datetime` | Start of the validity period (aware, UTC). |
| `not_after: datetime` | End of the validity period, inclusive (aware, UTC). |
| `vat_number: Optional[str]` | VAT registration number from the SAN directory name `UID`. |
| `invoice_types: Optional[str]` | Invoice-type flags from the SAN directory name `title`, such as `"1100"`. |
| `permits_standard_invoices: bool` |  |
| `permits_simplified_invoices: bool` |  |
| `public_key: PublicKey` | The public key. Raises `InvalidInputError` when it is not a secp256k1 key. |
| `public_key_spki_der: bytes` | The DER `SubjectPublicKeyInfo` of the key, whatever kind of key it is. Two certificates have the same key when these bytes are equal. `public_key` only reads a secp256k1 key; the certificate on a cleared invoice can have another kind. |

## Methods

### `close`

```python
close() -> None
```

Release the native object. Safe to call twice; `with` calls it for you.

### `to_pem`

```python
to_pem() -> str
```

### `to_der`

```python
to_der() -> bytes
```
