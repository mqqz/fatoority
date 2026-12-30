# CSR and private keys

Source: https://docs.fatoority.com/dart/reference/csr/

A certificate signing request (CSR) asks ZATCA for a certificate for your device. For a
walkthrough, see [Create a CSR](https://docs.fatoority.com/dart/guides/csr/).

## Properties

All nine are required. The middle column is the name in a properties file, like this
[example](https://docs.fatoority.com/assets/examples/csr.properties).

| Property | In a file | Value |
| --- | --- | --- |
| `commonName` | `csr.common.name` | A name for the device or program |
| `serialNumber` | `csr.serial.number` | Its serial number, in the form `1-Maker\|2-Model\|3-Number`, with something in each part |
| `organizationIdentifier` | `csr.organization.identifier` | The VAT number of the business: 15 digits that start and end with `3` |
| `organizationUnitName` | `csr.organization.unit.name` | The branch. For a member of a VAT group, whose VAT number has `1` as its 11th digit, the 10-digit TIN of the member. |
| `organizationName` | `csr.organization.name` | The registered name |
| `countryName` | `csr.country.name` | Two letters, such as `SA` |
| `invoiceType` | `csr.invoice.type` | Four digits, each `0` or `1`. `1000` is standard invoices, `0100` simplified, `1100` both. One of the first two has to be `1`. |
| `locationAddress` | `csr.location.address` | The address |
| `industryBusinessCategory` | `csr.industry.business.category` | The kind of business |

Text cannot be blank or contain `! @ # $ % & * _ <`, and the formats in the table are checked, so
that a mistake does not cost you an OTP. ZATCA can still refuse values that pass
these checks: the library does not look up your VAT number or serial number.

A file has one `key=value` per line, in UTF-8. Unknown keys are ignored, and the last of two
equal keys counts.

## Calls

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

## Formats

| Output | Content |
| --- | --- |
| Key as PEM or DER | The private key in PKCS#8 format, without a password. Keep it secret: you need it to sign invoices. |
| CSR as PEM or DER | The request |
| CSR as Base64 | The DER bytes in Base64 |
| CSR as PEM in Base64 | What ZATCA expects. The [API client](https://docs.fatoority.com/dart/reference/api-client/) sends this for you. |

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
there, and finish with the signature. See [HSM and KMS signing](https://docs.fatoority.com/dart/guides/external-signing/).
