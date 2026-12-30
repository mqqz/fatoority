[All types](https://docs.fatoority.com/csharp/reference/api/)

# CsrProperties

Source: https://docs.fatoority.com/csharp/reference/api/CsrProperties/

The device and organization details that go into a certificate request.

```csharp
public class CsrProperties : IDisposable
```

## Create

### `Create`

```csharp
static CsrProperties Create(
    string commonName,
    string serialNumber,
    string organizationIdentifier,
    string organizationUnitName,
    string organizationName,
    string countryName,
    string invoiceType,
    string locationAddress,
    string industryBusinessCategory
)
```

### `FromStr`

```csharp
static CsrProperties FromStr(string properties)
```

Parse `csr.*` properties text.

### `FromFile`

```csharp
static CsrProperties FromFile(string path)
```

## Methods

### `Build`

```csharp
Csr Build(SigningKey key, ZatcaEnvironment env)
```

### `BeginSigning`

```csharp
PendingCsrSignature BeginSigning(PublicKey publicKey, ZatcaEnvironment env)
```

Prepare a CSR for a key held by an external signer (HSM, KMS, ...).

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
