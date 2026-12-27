---
title: ZATCA CSR and Private Key Reference
description: Create ZATCA certificate signing requests and secp256k1 keys with fatoority for {{ language }}. Every property, key format and CSR format.
languages: [python, javascript, csharp, kotlin, java, dart, rust, c]
---

# CSR and private keys

A certificate signing request (CSR) asks ZATCA for a certificate for your device. For a
walkthrough, see [Create a CSR](../guides/csr.md).

## Properties

All nine are required. The middle column is the name in a properties file, like this
[example](/assets/examples/csr.properties).

| Property | In a file | Value |
| --- | --- | --- |
| `{{ name("common_name") }}` | `csr.common.name` | A name for the device or program |
| `{{ name("serial_number") }}` | `csr.serial.number` | Its serial number, in the form <code>1-Maker&#124;2-Model&#124;3-Number</code>, with something in each part |
| `{{ name("organization_identifier") }}` | `csr.organization.identifier` | The VAT number of the business: 15 digits that start and end with `3` |
| `{{ name("organization_unit_name") }}` | `csr.organization.unit.name` | The branch. For a member of a VAT group, whose VAT number has `1` as its 11th digit, the 10-digit TIN of the member. |
| `{{ name("organization_name") }}` | `csr.organization.name` | The registered name |
| `{{ name("country_name") }}` | `csr.country.name` | Two letters, such as `SA` |
| `{{ name("invoice_type") }}` | `csr.invoice.type` | Four digits, each `0` or `1`. `1000` is standard invoices, `0100` simplified, `1100` both. One of the first two has to be `1`. |
| `{{ name("location_address") }}` | `csr.location.address` | The address |
| `{{ name("industry_business_category") }}` | `csr.industry.business.category` | The kind of business |

Text cannot be blank or contain `! @ # $ % & * _ <`, and the formats in the table are checked, so
that a mistake does not cost you a one-time password. ZATCA can still refuse values that pass
these checks: the library does not look up your VAT number or serial number.

A file has one `key=value` per line, in UTF-8. Unknown keys are ignored, and the last of two
equal keys counts.

## Calls

=== "Rust"

    Import `CsrProperties`, `CsrFields`, `SigningKey`, and `Csr` from `fatoora_core::csr`, and
    `Environment` from `fatoora_core::config`.

    ```rust
    CsrProperties::new(CsrFields {
        common_name: String, serial_number: String,
        organization_identifier: String, organization_unit_name: String,
        organization_name: String, country_name: String,
        invoice_type: String, location_address: String,
        industry_business_category: String,
    }) -> Result<CsrProperties, CsrError>
    ```

    Fields are named, so they cannot be passed in the wrong order. A failed rule
    returns `CsrError::Validation { field, message }`, where `field` is the
    `CsrFields` field name, such as `"invoice_type"`.

    | Call | Returns |
    | --- | --- |
    | `text.parse::<CsrProperties>()` / `CsrProperties::from_str(text: &str)` | `Result<CsrProperties, CsrError>` |
    | `CsrProperties::from_file(path: impl AsRef<Path>)` | `Result<CsrProperties, CsrError>` |
    | `properties.build(key: &SigningKey, env: Environment)` | `Result<Csr, CsrError>` |
    | `properties.begin_signing(public_key: &PublicKey, env: Environment)` | `Result<PendingCsrSignature, CsrError>`; see [below](#keys-outside-your-program) |
    | `PublicKey::from_spki_der` / `from_spki_pem` / `from_sec1` (`fatoora_core::certificate`) | `Result<PublicKey, CertificateError>` |
    | `public_key.to_spki_der()` / `to_spki_pem()` / `to_sec1()` | `Vec<u8>` / `String` / `Vec<u8>`, the uncompressed point |

    ### Private keys and CSRs

    | Call | Returns |
    | --- | --- |
    | `SigningKey::generate()` | `SigningKey` |
    | `SigningKey::from_pem(pem: &str)` | `Result<SigningKey, CsrError>` |
    | `SigningKey::from_der(der: &[u8])` | `Result<SigningKey, CsrError>` |
    | `key.to_pem()` / `key.to_der()` | `Result<String, CsrError>` / `Result<Vec<u8>, CsrError>` |
    | `Csr::from_pem(pem: &str)` | `Result<Csr, CsrError>` |
    | `Csr::from_der(der: &[u8])` | `Result<Csr, CsrError>` |
    | `csr.to_pem()` / `csr.to_der()` | `Result<String, CsrError>` / `Result<Vec<u8>, CsrError>` |
    | `csr.to_base64()` / `csr.to_pem_base64()` | `Result<String, CsrError>` |
    | `csr.subject_string()` | `String` |
    | `csr.extension_values_der()` | `Vec<Vec<u8>>` |
    | `key.public_key()` | `PublicKey` |
    | `csr.public_key()` | `Result<PublicKey, CertificateError>` |
    | `csr.verify()` | `Result<(), CsrError>`; `InvalidSignature` if the request is not signed by its key |

=== "Python"

    ```python
    CsrProperties(
        *, common_name: str, serial_number: str, organization_identifier: str,
        organization_unit_name: str, organization_name: str, country_name: str,
        invoice_type: str, location_address: str, industry_business_category: str,
    ) -> CsrProperties
    ```

    Every field is keyword-only.

    | Call | Returns |
    | --- | --- |
    | `CsrProperties.from_str(text: str)` | `CsrProperties` |
    | `CsrProperties.from_file(path: str | os.PathLike)` | `CsrProperties` |
    | `properties.build(key: SigningKey, env: Environment)` | `Csr` |
    | `properties.begin_signing(public_key: PublicKey, env: Environment)` | `PendingCsrSignature` (`prehash`, `finish_der`, `finish_raw`) |
    | `PublicKey.from_spki_der(der)` / `from_spki_pem(pem)` / `from_sec1(point)` | `PublicKey` |
    | `public_key.to_spki_der()` / `to_spki_pem()` / `to_sec1()` | `bytes` / `str` / `bytes`, the uncompressed point |
    | `SigningKey.generate()` | `SigningKey` |
    | `SigningKey.from_pem(pem: str)` / `SigningKey.from_der(der: bytes)` | `SigningKey` |
    | `key.to_pem()` / `key.to_der()` | `str` / `bytes` |
    | `Csr.from_pem(pem: str)` / `Csr.from_der(der: bytes)` | `Csr` |
    | `csr.to_pem()` / `csr.to_der()` | `str` / `bytes` |
    | `csr.to_base64()` / `csr.to_pem_base64()` | `str` |
    | `csr.subject_string` | `str` (property) |
    | `csr.extension_values_der` | `list[bytes]` (property) |
    | `key.public_key` / `csr.public_key` | `PublicKey` (property). Two of them are equal when the keys are. |
    | `csr.verify()` | `None`; raises `InvalidInputError` if the request is not signed by its key |

=== "JavaScript"

    ```javascript
    const properties = CsrProperties.create(
      commonName, serialNumber, organizationIdentifier, organizationUnitName,
      organizationName, countryName, invoiceType, locationAddress,
      industryBusinessCategory,
    );
    ```

    All nine arguments are strings.

    | Call | Returns |
    | --- | --- |
    | `CsrProperties.fromStr(text)` | `CsrProperties`; `text` is a string. |
    | `properties.build(key, env)` | `Csr`; `key` is a `SigningKey`, `env` is an `Environment`. |
    | `properties.beginSigning(publicKey, env)` | `PendingCsrSignature` (`prehash()`, `finishDer`, `finishRaw`) |
    | `PublicKey.fromSpkiDer(der)` / `fromSpkiPem(pem)` / `fromSec1(point)` | `PublicKey` |
    | `publicKey.toSpkiDer()` / `toSpkiPem()` / `toSec1()` | `Bytes` / String / `Bytes`, the uncompressed point |
    | `SigningKey.generate()` | `SigningKey` |
    | `SigningKey.fromPem(pem)` / `SigningKey.fromDer(der)` | `SigningKey`; pass PEM string / PKCS#8 DER `Uint8Array`. |
    | `key.toPem()` / `key.toDer()` | String / `Bytes` |
    | `Csr.fromPem(pem)` / `Csr.fromDer(der)` | `Csr`; pass a PEM string / the CSR DER as a `Uint8Array`. |
    | `csr.toPem()` / `csr.toDer()` | String / `Bytes` |
    | `csr.toBase64()` / `csr.toPemBase64()` | String |
    | `csr.subjectString` | String (property) |
    | `csr.extensionValuesDer()` | `BytesList` |
    | `key.publicKey()` / `csr.publicKey()` | `PublicKey`. Compare the bytes of `toSpkiDer()`. |
    | `csr.verify()` | Nothing; throws `InvalidInputError` if the request is not signed by its key |

    There is no function for files: read the file yourself and pass its text.
    `bytes.toUint8Array()` copies the bytes, and `list.toArray()` all the values of a `BytesList`.

=== "C#"

    `CsrProperties.Create(commonName, serialNumber, organizationIdentifier,
    organizationUnitName, organizationName, countryName, invoiceType, locationAddress,
    industryBusinessCategory)` takes nine `string` values and returns `CsrProperties`.

    | Call | Input | Returns |
    | --- | --- | --- |
    | `CsrProperties.FromStr(text)` | `string` properties text | `CsrProperties` |
    | `CsrProperties.FromFile(path)` | `string` file path | `CsrProperties` |
    | `properties.Build(key, env)` | `SigningKey`, `ZatcaEnvironment` | `Csr` |
    | `properties.BeginSigning(publicKey, env)` | `PublicKey`, `ZatcaEnvironment` | `PendingCsrSignature` (`Prehash()`, `FinishDer`, `FinishRaw`) |
    | `PublicKey.FromSpkiDer(der)` / `FromSpkiPem(pem)` / `FromSec1(point)` | `byte[]` / `string` / `byte[]` | `PublicKey` |
    | `publicKey.ToSpkiDer()` / `ToSpkiPem()` / `ToSec1()` | None | `Bytes` / `string` / `Bytes`, the uncompressed point |
    | `SigningKey.Generate()` | None | `SigningKey` |
    | `SigningKey.FromPem(pem)` | `string` PKCS#8 PEM | `SigningKey` |
    | `SigningKey.FromDer(der)` | `byte[]` PKCS#8 DER | `SigningKey` |
    | `key.ToPem()` / `key.ToDer()` | None | `string` / `Bytes` |
    | `Csr.FromPem(pem)` | `string` CSR PEM | `Csr` |
    | `Csr.FromDer(der)` | `byte[]` CSR DER | `Csr` |
    | `csr.ToPem()` / `csr.ToDer()` | None | `string` / `Bytes` |
    | `csr.ToBase64()` / `csr.ToPemBase64()` | None | `string` |
    | `csr.SubjectString` | Property | `string` |
    | `csr.ExtensionValuesDer()` | None | `BytesList` |
    | `key.PublicKey()` / `csr.PublicKey()` | None | `PublicKey`. Compare the bytes of `ToSpkiDer()`. |
    | `csr.Verify()` | None | Nothing; throws `InvalidInputException` if the request is not signed by its key |

    `bytes.ToArray()` copies the bytes into a `byte[]`, and `list.ToList()` a `BytesList` into an
    `IReadOnlyList<byte[]>`.

=== "Kotlin"

    `CsrProperties.create(commonName, serialNumber, organizationIdentifier,
    organizationUnitName, organizationName, countryName, invoiceType, locationAddress,
    industryBusinessCategory)` takes nine `String` values and returns `CsrProperties`.

    | Call | Input | Returns |
    | --- | --- | --- |
    | `CsrProperties.fromStr(text)` | `String` properties text | `CsrProperties` |
    | `CsrProperties.fromFile(path)` | `String` file path | `CsrProperties` |
    | `properties.build(key, env)` | `SigningKey`, `Environment` | `Csr` |
    | `properties.beginSigning(publicKey, env)` | `PublicKey`, `Environment` | `PendingCsrSignature` (`prehash()`, `finishDer`, `finishRaw`) |
    | `PublicKey.fromSpkiDer(der)` / `fromSpkiPem(pem)` / `fromSec1(point)` | bytes / `String` / bytes | `PublicKey` |
    | `publicKey.toSpkiDer()` / `toSpkiPem()` / `toSec1()` | None | `Bytes` / `String` / `Bytes`, the uncompressed point |
    | `SigningKey.generate()` | None | `SigningKey` |
    | `SigningKey.fromPem(pem)` | `String` PKCS#8 PEM | `SigningKey` |
    | `SigningKey.fromDer(der)` | `ByteArray` PKCS#8 DER | `SigningKey` |
    | `key.toPem()` / `key.toDer()` | None | `String` / `Bytes` |
    | `Csr.fromPem(pem)` | `String` CSR PEM | `Csr` |
    | `Csr.fromDer(der)` | `ByteArray` CSR DER | `Csr` |
    | `csr.toPem()` / `csr.toDer()` | None | `String` / `Bytes` |
    | `csr.toBase64()` / `csr.toPemBase64()` | None | `String` |
    | `csr.subjectString` | None | `String` |
    | `csr.extensionValuesDer()` | None | `BytesList` |
    | `key.publicKey()` / `csr.publicKey()` | None | `PublicKey`. Compare the bytes of `toSpkiDer()`. |
    | `csr.verify()` | None | Nothing; throws `InvalidInputException` if the request is not signed by its key |

    `bytes.toByteArray()` copies the bytes into a `ByteArray`, and `list.toList()` a `BytesList` into a
    `List<ByteArray>`.

=== "Java"

    `CsrProperties.create(commonName, serialNumber, organizationIdentifier,
    organizationUnitName, organizationName, countryName, invoiceType, locationAddress,
    industryBusinessCategory)` takes nine `String` values and returns `CsrProperties`.

    | Call | Input | Returns |
    | --- | --- | --- |
    | `CsrProperties.fromStr(text)` | `String` properties text | `CsrProperties` |
    | `CsrProperties.fromFile(path)` | `String` file path | `CsrProperties` |
    | `properties.build(key, env)` | `SigningKey`, `Environment` | `Csr` |
    | `properties.beginSigning(publicKey, env)` | `PublicKey`, `Environment` | `PendingCsrSignature` (`prehash()`, `finishDer`, `finishRaw`) |
    | `PublicKey.fromSpkiDer(der)` / `fromSpkiPem(pem)` / `fromSec1(point)` | bytes / `String` / bytes | `PublicKey` |
    | `publicKey.toSpkiDer()` / `toSpkiPem()` / `toSec1()` | None | `Bytes` / `String` / `Bytes`, the uncompressed point |
    | `SigningKey.generate()` | None | `SigningKey` |
    | `SigningKey.fromPem(pem)` | `String` PKCS#8 PEM | `SigningKey` |
    | `SigningKey.fromDer(der)` | `byte[]` PKCS#8 DER | `SigningKey` |
    | `key.toPem()` / `key.toDer()` | None | `String` / `Bytes` |
    | `Csr.fromPem(pem)` | `String` CSR PEM | `Csr` |
    | `Csr.fromDer(der)` | `byte[]` CSR DER | `Csr` |
    | `csr.toPem()` / `csr.toDer()` | None | `String` / `Bytes` |
    | `csr.toBase64()` / `csr.toPemBase64()` | None | `String` |
    | `csr.getSubjectString()` | None | `String` |
    | `csr.extensionValuesDer()` | None | `BytesList` |
    | `key.publicKey()` / `csr.publicKey()` | None | `PublicKey`. Compare the bytes of `toSpkiDer()`. |
    | `csr.verify()` | None | Nothing; throws `InvalidInputException` if the request is not signed by its key |

    `bytes.toByteArray()` copies the bytes into a `byte[]`, and `list.toList()` a `BytesList` into a
    `List<byte[]>`.

=== "Dart"

    `CsrProperties({commonName, serialNumber, organizationIdentifier,
    organizationUnitName, organizationName, countryName, invoiceType, locationAddress,
    industryBusinessCategory})` takes nine required named `String` values.

    | Call | Input | Returns |
    | --- | --- | --- |
    | `CsrProperties.parse(text)` | `String` properties text | `CsrProperties` |
    | `CsrProperties.fromFile(path)` | `String` file path | `CsrProperties` |
    | `properties.build(key, environment)` | `SigningKey`, `Environment` | `Csr` |
    | `properties.beginSigning(publicKey, environment)` | `PublicKey`, `Environment` | `PendingCsrSignature` (`prehash`, `finishDer`, `finishRaw`) |
    | `PublicKey.fromSpkiDer(der)` / `fromSpkiPem(pem)` / `fromSec1(point)` | bytes / `String` / bytes | `PublicKey` |
    | `publicKey.toSpkiDer()` / `toSpkiPem()` / `toSec1()` | None | `Uint8List` / `String` / `Uint8List`, the uncompressed point |
    | `SigningKey.generate()` | None | `SigningKey` |
    | `SigningKey.fromPem(pem)` / `fromDer(der)` | PKCS#8 `String` / bytes | `SigningKey` |
    | `key.toPem()` / `key.toDer()` | None | `String` / `Uint8List` |
    | `Csr.fromPem(pem)` / `Csr.fromDer(der)` | CSR `String` / DER bytes | `Csr` |
    | `csr.toPem()` / `csr.toDer()` | None | `String` / `Uint8List` |
    | `csr.toBase64()` / `csr.toPemBase64()` | None | `String` |
    | `csr.subject` | None | `String` |
    | `csr.extensionValuesDer` | None | `List<Uint8List>` |
    | `key.publicKey()` / `csr.publicKey()` | None | `PublicKey`. Compare the bytes of `toSpkiDer()`. |
    | `csr.verify()` | None | Nothing; throws `InvalidInputException` if the request is not signed by its key |

    Only `SigningKey` and `PendingCsrSignature` need `dispose()`.

=== "C"

    ```c
    typedef struct FatooraCsrOptions {
        const char *common_name;
        const char *serial_number;
        const char *organization_identifier;
        const char *organization_unit_name;
        const char *organization_name;
        const char *country_name;
        const char *invoice_type;
        const char *location_address;
        const char *industry_business_category;
    } FatooraCsrOptions;

    FatooraStatus fatoora_csr_properties_new(
        const FatooraCsrOptions *options, FatooraCsrProperties **out, FatooraError **error);
    FatooraStatus fatoora_csr_properties_from_str(
        const char *properties, FatooraCsrProperties **out, FatooraError **error);
    FatooraStatus fatoora_csr_properties_from_file(
        const char *path, FatooraCsrProperties **out, FatooraError **error);
    FatooraStatus fatoora_csr_properties_build(
        const FatooraCsrProperties *self, const FatooraSigningKey *key, FatooraEnvironment env,
        FatooraCsr **out, FatooraError **error);
    FatooraStatus fatoora_csr_properties_begin_signing(
        const FatooraCsrProperties *self, const FatooraPublicKey *public_key,
        FatooraEnvironment env, FatooraPendingCsrSignature **out, FatooraError **error);
    FatooraStatus fatoora_public_key_from_spki_der(
        const uint8_t *der, size_t der_len, FatooraPublicKey **out, FatooraError **error);
    FatooraStatus fatoora_public_key_to_spki_der(
        const FatooraPublicKey *self, FatooraBytes **out, FatooraError **error);
    FatooraStatus fatoora_public_key_to_spki_pem(
        const FatooraPublicKey *self, char **out, FatooraError **error);
    FatooraStatus fatoora_public_key_to_sec1( /* the uncompressed point, 65 bytes */
        const FatooraPublicKey *self, FatooraBytes **out, FatooraError **error);
    FatooraStatus fatoora_signing_key_generate(FatooraSigningKey **out, FatooraError **error);
    FatooraStatus fatoora_signing_key_from_pem(
        const char *pem, FatooraSigningKey **out, FatooraError **error);
    FatooraStatus fatoora_signing_key_from_der(
        const uint8_t *der, size_t der_len, FatooraSigningKey **out, FatooraError **error);
    FatooraStatus fatoora_signing_key_to_pem(
        const FatooraSigningKey *self, char **out, FatooraError **error);
    FatooraStatus fatoora_signing_key_to_der(
        const FatooraSigningKey *self, FatooraBytes **out, FatooraError **error);
    FatooraStatus fatoora_csr_from_pem(
        const char *pem, FatooraCsr **out, FatooraError **error);
    FatooraStatus fatoora_csr_from_der(
        const uint8_t *der, size_t der_len, FatooraCsr **out, FatooraError **error);
    FatooraStatus fatoora_csr_to_pem(const FatooraCsr *self, char **out, FatooraError **error);
    FatooraStatus fatoora_csr_to_der(
        const FatooraCsr *self, FatooraBytes **out, FatooraError **error);
    FatooraStatus fatoora_csr_to_base64(const FatooraCsr *self, char **out, FatooraError **error);
    FatooraStatus fatoora_csr_to_pem_base64(
        const FatooraCsr *self, char **out, FatooraError **error);
    FatooraStatus fatoora_csr_subject_string(
        const FatooraCsr *self, char **out, FatooraError **error);
    FatooraStatus fatoora_csr_extension_values_der(
        const FatooraCsr *self, FatooraBytesList **out, FatooraError **error);
    FatooraStatus fatoora_signing_key_public_key(
        const FatooraSigningKey *self, FatooraPublicKey **out, FatooraError **error);
    FatooraStatus fatoora_csr_public_key(
        const FatooraCsr *self, FatooraPublicKey **out, FatooraError **error);
    FatooraStatus fatoora_csr_verify( /* FATOORA_INVALID_INPUT if it is not signed by its key */
        const FatooraCsr *self, FatooraError **error);
    ```

    Every option is required. Public keys can also come from `fatoora_public_key_from_spki_pem` and
    `fatoora_public_key_from_sec1`.

    You own every result. Free it with the matching function, such as `fatoora_csr_free`,
    `fatoora_signing_key_free` or `fatoora_bytes_free`, and text with `fatoora_string_free`.

## Formats

| Output | Content |
| --- | --- |
| Key as PEM or DER | The private key in PKCS#8 format, without a password. Keep it secret: you need it to sign invoices. |
| CSR as PEM or DER | The request |
| CSR as Base64 | The DER bytes in Base64 |
| CSR as PEM in Base64 | What ZATCA expects. The [API client](api-client.md) sends this for you. |

Nothing is written to disk. Save the key and the CSR yourself.

## A saved CSR and key { #saved-csr }

Before you send a CSR that you saved, check that it still belongs to the key that you saved with it.
ZATCA issues the certificate for the public key in the request, and the request uses up a one-time
password. With another key, you only notice when the certificate arrives and does not fit.

| Check | How |
| --- | --- |
| The request and the key belong together | The public key of the request equals the public key of the signing key{% if slug != "python" and slug != "rust" %}: compare their DER bytes{% endif %} |
| The request is whole | Verify it. Reading a request from PEM or DER does not check its signature, so a request that was cut or changed is read without an error. |

Verifying does not check the fields. ZATCA does that when you send the request.

## Keys outside your program

When the key is in an HSM or a cloud key service, begin with its public key, sign the prehash
there, and finish with the signature. See [HSM and KMS signing](../guides/external-signing.md).
