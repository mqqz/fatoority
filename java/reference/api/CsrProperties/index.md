[All types](https://docs.fatoority.com/java/reference/api/)

# CsrProperties

Source: https://docs.fatoority.com/java/reference/api/CsrProperties/

The device and organization details that go into a certificate request.

```java
class CsrProperties implements AutoCloseable
```

## Create

### `create`

```java
static CsrProperties create(
    String commonName,
    String serialNumber,
    String organizationIdentifier,
    String organizationUnitName,
    String organizationName,
    String countryName,
    String invoiceType,
    String locationAddress,
    String industryBusinessCategory
)
```

### `fromStr`

```java
static CsrProperties fromStr(String properties)
```

Parse `csr.*` properties text.

### `fromFile`

```java
static CsrProperties fromFile(String path)
```

Load a `csr.*` properties file.

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `build`

```java
Csr build(SigningKey key, Environment env)
```

### `beginSigning`

```java
PendingCsrSignature beginSigning(PublicKey publicKey, Environment env)
```

Prepare a CSR for a key held by an external signer (HSM, KMS, ...).
