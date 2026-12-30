[All types](https://docs.fatoority.com/csharp/reference/api/)

# ProductionCsid

Source: https://docs.fatoority.com/csharp/reference/api/ProductionCsid/

Production-type credentials, used for reporting and clearance.

```csharp
public class ProductionCsid : IDisposable
```

## Create

### `Create`

```csharp
static ProductionCsid Create(
    ZatcaEnvironment environment,
    string? requestId,
    string token,
    string secret
)
```

### `DecodeResponse`

```csharp
static ProductionCsid DecodeResponse(
    ZatcaEnvironment environment,
    ZatcaHttpResponse response
)
```

Decode the response to a first request for production credentials, for example one stored before a restart, with `ZatcaHttpResponse.Create`. `environment` is the one the request went to: the response does not say it. The body has the token and secret, so protect it like the credentials. If the part with them is missing, this throws a `NetworkException`. Decode a renewal with `RenewalOutcome.DecodeResponse` instead.

## Properties

| Property |
| --- |
| `ZatcaEnvironment Env { get; }` |
| `string? RequestId { get; }` |
| `string BinarySecurityToken { get; }` |
| `string Secret { get; }` |

## Methods

### `Certificate`

```csharp
Certificate Certificate()
```

The certificate in the binary security token, to sign invoices with or to check its expiry.

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
