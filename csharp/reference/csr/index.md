# CSR and private keys

Source: https://docs.fatoority.com/csharp/reference/csr/

A certificate signing request (CSR) asks ZATCA for a certificate for your device. For a
walkthrough, see [Create a CSR](https://docs.fatoority.com/csharp/guides/csr/).

## Properties

All nine are required. The middle column is the name in a properties file, like this
[example](https://docs.fatoority.com/assets/examples/csr.properties).

| Property | In a file | Value |
| --- | --- | --- |
| `CommonName` | `csr.common.name` | A name for the device or program |
| `SerialNumber` | `csr.serial.number` | Its serial number, in the form `1-Maker\|2-Model\|3-Number`, with something in each part |
| `OrganizationIdentifier` | `csr.organization.identifier` | The VAT number of the business: 15 digits that start and end with `3` |
| `OrganizationUnitName` | `csr.organization.unit.name` | The branch. For a member of a VAT group, whose VAT number has `1` as its 11th digit, the 10-digit TIN of the member. |
| `OrganizationName` | `csr.organization.name` | The registered name |
| `CountryName` | `csr.country.name` | Two letters, such as `SA` |
| `InvoiceType` | `csr.invoice.type` | Four digits, each `0` or `1`. `1000` is standard invoices, `0100` simplified, `1100` both. One of the first two has to be `1`. |
| `LocationAddress` | `csr.location.address` | The address |
| `IndustryBusinessCategory` | `csr.industry.business.category` | The kind of business |

Text cannot be blank or contain `! @ # $ % & * _ <`, and the formats in the table are checked, so
that a mistake does not cost you an OTP. ZATCA can still refuse values that pass
these checks: the library does not look up your VAT number or serial number.

A file has one `key=value` per line, in UTF-8. Unknown keys are ignored, and the last of two
equal keys counts.

## Calls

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

## Formats

| Output | Content |
| --- | --- |
| Key as PEM or DER | The private key in PKCS#8 format, without a password. Keep it secret: you need it to sign invoices. |
| CSR as PEM or DER | The request |
| CSR as Base64 | The DER bytes in Base64 |
| CSR as PEM in Base64 | What ZATCA expects. The [API client](https://docs.fatoority.com/csharp/reference/api-client/) sends this for you. |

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
there, and finish with the signature. See [HSM and KMS signing](https://docs.fatoority.com/csharp/guides/external-signing/).
