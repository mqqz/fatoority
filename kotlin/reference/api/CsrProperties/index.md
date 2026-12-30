[All types](https://docs.fatoority.com/kotlin/reference/api/)

# CsrProperties

Source: https://docs.fatoority.com/kotlin/reference/api/CsrProperties/

The device and organization details that go into a certificate request.

```kotlin
class CsrProperties : AutoCloseable
```

## Create

### `create`

```kotlin
fun create(
    commonName: String,
    serialNumber: String,
    organizationIdentifier: String,
    organizationUnitName: String,
    organizationName: String,
    countryName: String,
    invoiceType: String,
    locationAddress: String,
    industryBusinessCategory: String
): CsrProperties
```

### `fromStr`

```kotlin
fun fromStr(properties: String): CsrProperties
```

Parse `csr.*` properties text.

### `fromFile`

```kotlin
fun fromFile(path: String): CsrProperties
```

Load a `csr.*` properties file.

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.

### `build`

```kotlin
fun build(key: SigningKey, env: Environment): Csr
```

### `beginSigning`

```kotlin
fun beginSigning(publicKey: PublicKey, env: Environment): PendingCsrSignature
```

Prepare a CSR for a key held by an external signer (HSM, KMS, ...).
