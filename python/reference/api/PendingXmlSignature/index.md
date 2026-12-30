[All types](https://docs.fatoority.com/python/reference/api/)

# PendingXmlSignature

Source: https://docs.fatoority.com/python/reference/api/PendingXmlSignature/

Invoice XML waiting for an external signature.

## Properties

| Property | Description |
| --- | --- |
| `prehash: bytes` | The exact 32 bytes to sign with ECDSA secp256k1. Do not hash them again. |

## Methods

### `close`

```python
close() -> None
```

Release the native object. Safe to call twice; `with` calls it for you.

### `finish_der`

```python
finish_der(signature: bytes) -> str
```

Finish with a DER ECDSA signature and return the signed XML.

### `finish_raw`

```python
finish_raw(signature: bytes) -> str
```

Finish with a raw 64-byte `r || s` signature and return the signed XML.
