[All types](https://docs.fatoority.com/csharp/reference/api/)

# Xml

Source: https://docs.fatoority.com/csharp/reference/api/Xml/

Validates, hashes and signs invoice XML text.

```csharp
public class Xml : IDisposable
```

## Functions

### `BeginSigning`

```csharp
static PendingXmlSignature BeginSigning(string xml, Certificate certificate)
```

### `Validate`

```csharp
static bool Validate(string xml)
```

Check the XML against the UBL schema and business rules; throws on failure.

### `ComputeInvoiceHash`

```csharp
static string ComputeInvoiceHash(string xml)
```

Calculate the Base64 invoice hash of invoice XML, signed or not. The next invoice needs it as its previous invoice hash. It is not a checksum of the text: the signature and the QR code are left out. This does not check the signature or the hash inside the invoice; `SignedInvoice.fromXml` does.

### `Hash`

```csharp
static string Hash(string xml)
```

Deprecated: renamed to `ComputeInvoiceHash`.

### `BeginSigningAt`

```csharp
static PendingXmlSignature BeginSigningAt(
    string xml,
    Certificate certificate,
    DateTimeOffset signingTime
)
```

Prepares invoice XML for a signature from your own signer, at a time that you give: see `InvoiceSigner.SignAt`.

Throws `FatooraException` when the certificate is not valid then, or as `BeginSigning`.

### `ValidateZatca`

```csharp
static ZatcaValidationReport ValidateZatca(
    string xml,
    ZatcaValidationOptions? options = null
)
```

Runs ZATCA's validation rules locally and reports every finding.

An invoice with errors does not throw: check `ZatcaValidationReport.IsValid`.

Throws `FatooraException` when validation could not be completed.

## Methods

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
