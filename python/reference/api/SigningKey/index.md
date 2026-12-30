[All types](https://docs.fatoority.com/python/reference/api/)

# SigningKey

Source: https://docs.fatoority.com/python/reference/api/SigningKey/

A secp256k1 private key.

## Create

### `from_pem`

```python
from_pem(pem: str) -> SigningKey
```

### `from_der`

```python
from_der(der: bytes) -> SigningKey
```

### `generate`

```python
generate() -> SigningKey
```

## Properties

| Property | Description |
| --- | --- |
| `public_key: PublicKey` | The public key of this private key. It is not secret. Compare it with `Csr.public_key` or `Certificate.public_key` to see that a key that you saved belongs to a request or to a certificate. |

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
