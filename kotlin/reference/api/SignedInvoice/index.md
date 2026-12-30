[All types](https://docs.fatoority.com/kotlin/reference/api/)

# SignedInvoice

Source: https://docs.fatoority.com/kotlin/reference/api/SignedInvoice/

A signed invoice: the exact signed XML with its hash, signature and QR payload.

```kotlin
class SignedInvoice : AutoCloseable
```

## Create

### `fromXml`

```kotlin
fun fromXml(value: String): SignedInvoice
```

### `fromFile`

```kotlin
fun fromFile(value: String): SignedInvoice
```

### `fromSubmissionJson`

```kotlin
fun fromSubmissionJson(json: String): SignedInvoice
```

Read a signed invoice from its submission JSON, as written here or with `fatoora invoice-request`. The invoice keeps the exact XML and passes the same checks as signed XML. The UUID and the hash in the JSON must be those of the XML. Changes that the invoice hash leaves out, such as other line endings or comments, are not noticed.

## Properties

| Property |
| --- |
| `hash: String` The former name of `computeInvoiceHash`. |
| `xml: String` |
| `qrCode: String` |
| `signature: String` |
| `publicKey: String` The public key of the signing certificate as Base64 DER text, not a `PublicKey`. |
| `invoiceHash: String` The Base64 invoice hash stored in the signed XML. The next invoice needs it as its previous invoice hash. Signing and reading signed XML fail unless it matches the content. ZATCA's clearance does not change it. |
| `issuer: String` |
| `serial: String` |
| `certHash: String` |
| `signedPropsHash: String` |
| `signingTime: String` |
| `zatcaKeySignature: String?` Base64 signature value of the signing certificate, or null when absent. |

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.

### `data`

```kotlin
fun data(): InvoiceData
```

### `totals`

```kotlin
fun totals(): InvoiceTotals
```

### `ensureChainPosition`

```kotlin
fun ensureChainPosition(position: ChainPosition)
```

Fail unless the invoice has the position's counter and previous hash.

The error has an issue for each value that differs. Nothing else is checked.

### `validateForIssuance`

```kotlin
fun validateForIssuance(
    position: ChainPosition,
    evaluatedAt: OffsetDateTime? = null
): LocallyValidatedInvoice
```

Check the invoice strictly, as the last step before you issue and send it.

Runs every stage of the local ZATCA profile that applies, and checks that the invoice
has the counter and previous hash of `position`, and that the signing certificate
has the VAT number of the seller (the buyer, if self-billed), permits this type of
invoice and is within its validity period. A certificate that states no VAT number
or no invoice types gives a warning.

Success does not mean that ZATCA accepts the invoice.

- `evaluatedAt`: The time for the time-dependent rules and the certificate, now if null.

Throws `IssuanceValidationException` if a check finds an error, with every finding.

### `computeInvoiceHash`

```kotlin
fun computeInvoiceHash(): String
```

The Base64 invoice hash, calculated from the signed XML on each call. It always equals the stored hash, which needs no calculation.

### `toXmlBase64`

```kotlin
fun toXmlBase64(): String
```

### `toSubmissionJson`

```kotlin
fun toSubmissionJson(): String
```

The JSON body that ZATCA receives when the invoice is reported, cleared or checked for compliance: the invoice hash, the UUID and the exact signed XML in Base64. It has no credentials, but it does contain the whole invoice, so do not log it. The order of the fields and the spacing may change between versions of this library.

### `intoXml`

```kotlin
fun intoXml(): String
```
