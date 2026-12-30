[All types](https://docs.fatoority.com/java/reference/api/)

# Xml

Source: https://docs.fatoority.com/java/reference/api/Xml/

Validates, hashes and signs invoice XML text.

```java
class Xml implements AutoCloseable
```

## Functions

### `beginSigning`

```java
static PendingXmlSignature beginSigning(String xml, Certificate certificate)
```

Prepare invoice XML for an external signer (HSM, KMS, ...).

### `beginSigningAt`

```java
static PendingXmlSignature beginSigningAt(
    String xml,
    Certificate certificate,
    OffsetDateTime signingTime
)
```

`beginSigning` at a time that you give instead of the time of the system clock, for an
application that decides with another clock, such as its database, and for tests.

- `signingTime`: The certificate must be valid then, and it is the signing time in the
  invoice, which states it in UTC and whole seconds.

Throws `FatooraException` if the certificate is not valid at `signingTime`, and as `beginSigning`.

### `validate`

```java
static boolean validate(String xml)
```

Check the XML against the UBL schema and business rules, mirroring core `Validator.validateXml`. Returns true or a validation error.

### `computeInvoiceHash`

```java
static String computeInvoiceHash(String xml)
```

The Base64 invoice hash of invoice XML, signed or not. This is not a checksum of the text: the signature and the QR code are left out. It does not check the signature or the hash inside the invoice.

### `hash`

```java
static String hash(String xml)
```

The former name of `computeInvoiceHash`.

### `validateZatca`

```java
static ZatcaValidationReport validateZatca(String xml)
static ZatcaValidationReport validateZatca(
    String xml,
    ZatcaValidationOptions options
)
```

Run ZATCA's validation rules locally and report every finding.

An invoice with errors does not throw: check `ZatcaValidationReport.isValid`.

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.
