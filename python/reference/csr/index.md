# CSR and private keys

Source: https://docs.fatoority.com/python/reference/csr/

A certificate signing request (CSR) asks ZATCA for a certificate for your device. For a
walkthrough, see [Create a CSR](https://docs.fatoority.com/python/guides/csr/).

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

## Formats

| Output | Content |
| --- | --- |
| Key as PEM or DER | The private key in PKCS#8 format, without a password. Keep it secret: you need it to sign invoices. |
| CSR as PEM or DER | The request |
| CSR as Base64 | The DER bytes in Base64 |
| CSR as PEM in Base64 | What ZATCA expects. The [API client](https://docs.fatoority.com/python/reference/api-client/) sends this for you. |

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
there, and finish with the signature. See [HSM and KMS signing](https://docs.fatoority.com/python/guides/external-signing/).
