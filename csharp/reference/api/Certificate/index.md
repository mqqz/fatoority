[All types](https://docs.fatoority.com/csharp/reference/api/)

# Certificate

Source: https://docs.fatoority.com/csharp/reference/api/Certificate/

An X.509 certificate, such as the one ZATCA issues to a device.

```csharp
public class Certificate : IDisposable
```

## Create

### `FromPem`

```csharp
static Certificate FromPem(string pem)
```

### `FromDer`

```csharp
static Certificate FromDer(byte[] der)
```

### `FromBinarySecurityToken`

```csharp
static Certificate FromBinarySecurityToken(string token)
```

Read the certificate in a stored `binarySecurityToken`, which ZATCA encodes in Base64 twice. Any other form is an error. With credentials, use their `certificate`.

## Properties

| Property | Description |
| --- | --- |
| `string Subject { get; }` | Subject distinguished name (RFC 4514). |
| `string Issuer { get; }` | Issuer distinguished name (RFC 4514). |
| `string SerialNumber { get; }` | Serial number in decimal. |
| `string NotBefore { get; }` | Start of the validity period, RFC 3339 in UTC. |
| `string NotAfter { get; }` | End of the validity period (inclusive), RFC 3339 in UTC. |
| `string? VatNumber { get; }` | VAT registration number from the SAN directory name `UID`, if present. |
| `string? InvoiceTypes { get; }` | Invoice-type flags from the SAN directory name `title`, such as `1100`, if present. |
| `bool PermitsStandardInvoices { get; }` |  |
| `bool PermitsSimplifiedInvoices { get; }` |  |

## Methods

### `ToDer`

```csharp
Bytes ToDer()
```

### `ToPem`

```csharp
string ToPem()
```

### `PublicKeySpkiDer`

```csharp
Bytes PublicKeySpkiDer()
```

The DER `SubjectPublicKeyInfo` of the key, whatever kind of key it is. Two certificates have the same key when these bytes are the same. `public_key` only reads a secp256k1 key; the certificate on a cleared invoice can have another kind.

### `PublicKey`

```csharp
PublicKey PublicKey()
```

The public key. An error if it is not a secp256k1 key.

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
