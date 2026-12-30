[All types](https://docs.fatoority.com/python/reference/api/)

# Csr

Source: https://docs.fatoority.com/python/reference/api/Csr/

A certificate signing request.

## Create

### `from_der`

```python
from_der(der: bytes) -> Csr
```

### `from_pem`

```python
from_pem(pem: str) -> Csr
```

Read a certificate request from PEM text (`BEGIN CERTIFICATE REQUEST`).

## Properties

| Property |
| --- |
| `subject_string: str` |
| `extension_values_der: list[bytes]` |
| `public_key: PublicKey` The public key that the request asks a certificate for. Compare it with `SigningKey.public_key` before you send a request that you saved: a one-time password is used up by the request. Raises `InvalidInputError` when it is not a secp256k1 key. |

## Methods

### `close`

```python
close() -> None
```

Release the native object. Safe to call twice; `with` calls it for you.

### `to_base64`

```python
to_base64() -> str
```

### `to_pem_base64`

```python
to_pem_base64() -> str
```

### `to_der`

```python
to_der() -> bytes
```

### `to_pem`

```python
to_pem() -> str
```

### `verify`

```python
verify() -> None
```

Check that the request is signed by the private key of its public key.

`from_pem` and `from_der` do not check this. Raises `InvalidInputError` (the details type `csr_signature`) if the request was changed, cut or signed with another key. It does not check the fields.
