# CSR and private keys

Source: https://docs.fatoority.com/rust/reference/csr/

A certificate signing request (CSR) asks ZATCA for a certificate for your device. For a
walkthrough, see [Create a CSR](https://docs.fatoority.com/rust/guides/csr/).

## Properties

All nine are required. The middle column is the name in a properties file, like this
[example](https://docs.fatoority.com/assets/examples/csr.properties).

| Property | In a file | Value |
| --- | --- | --- |
| `common_name` | `csr.common.name` | A name for the device or program |
| `serial_number` | `csr.serial.number` | Its serial number, in the form `1-Maker\|2-Model\|3-Number`, with something in each part |
| `organization_identifier` | `csr.organization.identifier` | The VAT number of the business: 15 digits that start and end with `3` |
| `organization_unit_name` | `csr.organization.unit.name` | The branch. For a member of a VAT group, whose VAT number has `1` as its 11th digit, the 10-digit TIN of the member. |
| `organization_name` | `csr.organization.name` | The registered name |
| `country_name` | `csr.country.name` | Two letters, such as `SA` |
| `invoice_type` | `csr.invoice.type` | Four digits, each `0` or `1`. `1000` is standard invoices, `0100` simplified, `1100` both. One of the first two has to be `1`. |
| `location_address` | `csr.location.address` | The address |
| `industry_business_category` | `csr.industry.business.category` | The kind of business |

Text cannot be blank or contain `! @ # $ % & * _ <`, and the formats in the table are checked, so
that a mistake does not cost you an OTP. ZATCA can still refuse values that pass
these checks: the library does not look up your VAT number or serial number.

A file has one `key=value` per line, in UTF-8. Unknown keys are ignored, and the last of two
equal keys counts.

## Calls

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
| `properties.begin_signing(public_key: &PublicKey, env: Environment)` | `Result<PendingCsrSignature, CsrError>`; see [below](https://docs.fatoority.com/rust/reference/csr/#keys-outside-your-program) |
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

## Formats

| Output | Content |
| --- | --- |
| Key as PEM or DER | The private key in PKCS#8 format, without a password. Keep it secret: you need it to sign invoices. |
| CSR as PEM or DER | The request |
| CSR as Base64 | The DER bytes in Base64 |
| CSR as PEM in Base64 | What ZATCA expects. The [API client](https://docs.fatoority.com/rust/reference/api-client/) sends this for you. |

Nothing is written to disk. Save the key and the CSR yourself.

## A saved CSR and key

Before you send a CSR that you saved, check that it still belongs to the key that you saved with it.
ZATCA issues the certificate for the public key in the request, and the request uses up a one-time
password. With another key, you only notice when the certificate arrives and does not fit.

| Check | How |
| --- | --- |
| The request and the key belong together | The public key of the request equals the public key of the signing key |
| The request is whole | Verify it. Reading a request from PEM or DER does not check its signature, so a request that was cut or changed is read without an error. |

Verifying does not check the fields. ZATCA does that when you send the request.

## Keys outside your program

When the key is in an HSM or a cloud key service, begin with its public key, sign the prehash
there, and finish with the signature. See [HSM and KMS signing](https://docs.fatoority.com/rust/guides/external-signing/).
