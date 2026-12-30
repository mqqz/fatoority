# CSR and private keys

Source: https://docs.fatoority.com/c/reference/csr/

A certificate signing request (CSR) asks ZATCA for a certificate for your device. For a
walkthrough, see [Create a CSR](https://docs.fatoority.com/c/guides/csr/).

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
| CSR as PEM in Base64 | What ZATCA expects. The [API client](https://docs.fatoority.com/c/reference/api-client/) sends this for you. |

Nothing is written to disk. Save the key and the CSR yourself.

## A saved CSR and key

Before you send a CSR that you saved, check that it still belongs to the key that you saved with it.
ZATCA issues the certificate for the public key in the request, and the request uses up a one-time
password. With another key, you only notice when the certificate arrives and does not fit.

| Check | How |
| --- | --- |
| The request and the key belong together | The public key of the request equals the public key of the signing key: compare their DER bytes |
| The request is whole | Verify it. Reading a request from PEM or DER does not check its signature, so a request that was cut or changed is read without an error. |

Verifying does not check the fields. ZATCA does that when you send the request.

## Keys outside your program

When the key is in an HSM or a cloud key service, begin with its public key, sign the prehash
there, and finish with the signature. See [HSM and KMS signing](https://docs.fatoority.com/c/guides/external-signing/).
