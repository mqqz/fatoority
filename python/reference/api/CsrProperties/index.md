[All types](https://docs.fatoority.com/python/reference/api/)

# CsrProperties

Source: https://docs.fatoority.com/python/reference/api/CsrProperties/

The subject and extension fields of a ZATCA CSR (all keyword-only).

## Constructor

### `CsrProperties`

```python
CsrProperties(
    *,
    common_name: str,
    serial_number: str,
    organization_identifier: str,
    organization_unit_name: str,
    organization_name: str,
    country_name: str,
    invoice_type: str,
    location_address: str,
    industry_business_category: str
)
```

## Create

### `from_str`

```python
from_str(properties: str) -> CsrProperties
```

Parse CSR properties text (the ZATCA `csr.*=` properties format).

### `from_file`

```python
from_file(path: _StrPath) -> CsrProperties
```

Read and parse a CSR properties file.

## Methods

### `close`

```python
close() -> None
```

Release the native object. Safe to call twice; `with` calls it for you.

### `build`

```python
build(key: SigningKey, env: Environment) -> Csr
```

### `begin_signing`

```python
begin_signing(public_key: PublicKey, env: Environment) -> PendingCsrSignature
```

Prepare a CSR for a key held by an external signer (HSM, KMS, ...).
