[All types](https://docs.fatoority.com/kotlin/reference/api/)

# Xml

Source: https://docs.fatoority.com/kotlin/reference/api/Xml/

Validates, hashes and signs invoice XML text.

```kotlin
class Xml : AutoCloseable
```

## Functions

### `beginSigning`

```kotlin
fun beginSigning(xml: String, certificate: Certificate): PendingXmlSignature
```

Prepare invoice XML for an external signer (HSM, KMS, ...).

### `beginSigningAt`

```kotlin
fun beginSigningAt(
    xml: String,
    certificate: Certificate,
    signingTime: OffsetDateTime
): PendingXmlSignature
```

`beginSigning` at a time that you give instead of the time of the system clock, for an
application that decides with another clock, such as its database, and for tests.

- `signingTime`: The certificate must be valid then, and it is the signing time in the
  invoice, which states it in UTC and whole seconds.

Throws `FatooraException` if the certificate is not valid at `signingTime`, and as `beginSigning`.

### `validate`

```kotlin
fun validate(xml: String): Boolean
```

Check the XML against the UBL schema and business rules, mirroring core `Validator.validateXml`. Returns true or a validation error.

### `computeInvoiceHash`

```kotlin
fun computeInvoiceHash(xml: String): String
```

The Base64 invoice hash of invoice XML, signed or not. This is not a checksum of the text: the signature and the QR code are left out. It does not check the signature or the hash inside the invoice.

### `hash`

```kotlin
fun hash(xml: String): String
```

The former name of `computeInvoiceHash`.

### `validateZatca`

```kotlin
fun validateZatca(
    xml: String,
    options: ZatcaValidationOptions? = null
): ZatcaValidationReport
```

Run ZATCA's validation rules locally and report every finding.

An invoice with errors does not throw: check `ZatcaValidationReport.isValid`.

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.
