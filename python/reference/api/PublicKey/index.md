[All types](https://docs.fatoority.com/python/reference/api/)

# PublicKey

Source: https://docs.fatoority.com/python/reference/api/PublicKey/

A secp256k1 public key, from a certificate or for building a CSR for a key held in an HSM or KMS. Objects with the same key are equal, also after `close`.

## Create

### `from_spki_der`

```python
from_spki_der(der: bytes) -> PublicKey
```

DER `SubjectPublicKeyInfo`, as returned by AWS KMS `GetPublicKey`.

### `from_spki_pem`

```python
from_spki_pem(pem: str) -> PublicKey
```

PEM `SubjectPublicKeyInfo` (`BEGIN PUBLIC KEY`).

### `from_sec1`

```python
from_sec1(point: bytes) -> PublicKey
```

SEC1 point: uncompressed (65 bytes) or compressed (33 bytes).

## Methods

### `close`

```python
close()
```

### `to_spki_der`

```python
to_spki_der() -> bytes
```

DER `SubjectPublicKeyInfo`.

### `to_spki_pem`

```python
to_spki_pem() -> str
```

PEM `SubjectPublicKeyInfo` (`BEGIN PUBLIC KEY`).

### `to_sec1`

```python
to_sec1() -> bytes
```

Uncompressed SEC1 point: the byte 4, then X and Y (65 bytes).
