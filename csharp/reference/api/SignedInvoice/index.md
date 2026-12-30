[All types](https://docs.fatoority.com/csharp/reference/api/)

# SignedInvoice

Source: https://docs.fatoority.com/csharp/reference/api/SignedInvoice/

A signed invoice: the exact signed XML with its hash, signature and QR payload.

```csharp
public class SignedInvoice : IDisposable
```

## Create

### `FromXml`

```csharp
static SignedInvoice FromXml(string value)
```

### `FromFile`

```csharp
static SignedInvoice FromFile(string value)
```

### `FromSubmissionJson`

```csharp
static SignedInvoice FromSubmissionJson(string json)
```

Read a signed invoice from its submission JSON, as written here or with `fatoora invoice-request`. The invoice keeps the exact XML and passes the same checks as signed XML. The UUID and the hash in the JSON must be those of the XML. Changes that the invoice hash leaves out, such as other line endings or comments, are not noticed.

## Properties

| Property |
| --- |
| `string Hash { get; }` Deprecated: renamed to `ComputeInvoiceHash`. |
| `string Xml { get; }` |
| `string QrCode { get; }` |
| `string Signature { get; }` |
| `string PublicKey { get; }` The public key of the signing certificate as Base64 DER text, not a `PublicKey`. |
| `string InvoiceHash { get; }` The Base64 invoice hash stored in the signed XML. The next invoice needs it as its previous invoice hash. Signing and reading signed XML fail unless it matches the content. ZATCA's clearance does not change it. |
| `string Issuer { get; }` |
| `string Serial { get; }` |
| `string CertHash { get; }` |
| `string SignedPropsHash { get; }` |
| `string SigningTime { get; }` |
| `string? ZatcaKeySignature { get; }` Base64 signature value of the signing certificate, or null when absent. |

## Methods

### `Data`

```csharp
InvoiceData Data()
```

### `Totals`

```csharp
InvoiceTotals Totals()
```

### `EnsureChainPosition`

```csharp
void EnsureChainPosition(ChainPosition position)
```

Fail unless the invoice has the position's counter and previous hash.

The error has an issue for each value that differs. Nothing else is checked.

### `ComputeInvoiceHash`

```csharp
string ComputeInvoiceHash()
```

The Base64 invoice hash, calculated from the signed XML on each call. It always equals the stored hash, which needs no calculation.

### `ToXmlBase64`

```csharp
string ToXmlBase64()
```

### `ToSubmissionJson`

```csharp
string ToSubmissionJson()
```

The JSON body that ZATCA receives when the invoice is reported, cleared or checked for compliance: the invoice hash, the UUID and the exact signed XML in Base64. It has no credentials, but it does contain the whole invoice, so do not log it. The order of the fields and the spacing may change between versions of this library.

### `IntoXml`

```csharp
string IntoXml()
```

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.

### `ValidateForIssuance`

```csharp
LocallyValidatedInvoice ValidateForIssuance(
    ChainPosition position,
    DateTimeOffset? evaluatedAt = null
)
```

Checks the invoice strictly, as the last step before you issue and send it.

Runs every stage of the local ZATCA profile that applies, and checks that the invoice has the counter and previous hash of `position`, and that the signing certificate has the VAT number of the seller (the buyer, if self-billed), permits this type of invoice and is within its validity period. A certificate that states no VAT number or no invoice types gives a warning. Success does not mean that ZATCA accepts the invoice.

Throws `IssuanceValidationException` when a check found an error. It has every finding and the report.

Throws `FatooraException` when validation could not be completed.
