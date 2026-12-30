[All types](https://docs.fatoority.com/csharp/reference/api/)

# Csr

Source: https://docs.fatoority.com/csharp/reference/api/Csr/

A certificate signing request.

```csharp
public class Csr : IDisposable
```

## Create

### `FromDer`

```csharp
static Csr FromDer(byte[] der)
```

### `FromPem`

```csharp
static Csr FromPem(string pem)
```

Read a certificate request from PEM text (`BEGIN CERTIFICATE REQUEST`).

## Properties

| Property |
| --- |
| `string SubjectString { get; }` |

## Methods

### `ToDer`

```csharp
Bytes ToDer()
```

### `ToPem`

```csharp
string ToPem()
```

### `ToBase64`

```csharp
string ToBase64()
```

### `ToPemBase64`

```csharp
string ToPemBase64()
```

### `ExtensionValuesDer`

```csharp
BytesList ExtensionValuesDer()
```

### `PublicKey`

```csharp
PublicKey PublicKey()
```

The public key that the request asks a certificate for. Compare it with the public key of your signing key before you send a request that you saved: a one-time password is used up by the request. An error if it is not a secp256k1 key.

### `Verify`

```csharp
void Verify()
```

Checks that the request is signed by the private key of its public key. Reading a request from DER or PEM does not check this. An error if the request was changed, cut or signed with another key. It does not check the fields.

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
