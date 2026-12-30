[All types](https://docs.fatoority.com/csharp/reference/api/)

# RenewalRequest

Source: https://docs.fatoority.com/csharp/reference/api/RenewalRequest/

A prepared request to renew production credentials, to send with your own HTTP client.

```csharp
public class RenewalRequest : IDisposable
```

## Properties

| Property |
| --- |
| `string Method { get; }` |
| `string Url { get; }` |
| `string HeadersJson { get; }` |
| `ZatcaEnvironment Env { get; }` The environment of this request. Store it with the response to decode that later with `RenewalOutcome`. |

## Methods

### `Body`

```csharp
Bytes Body()
```

### `Decode`

```csharp
RenewalOutcome Decode(ushort status, byte[] body)
```

Deprecated: Decode the whole HTTP response. A status and a body do not say if a part is missing, or how long to wait.

### `DecodeResponse`

```csharp
RenewalOutcome DecodeResponse(ZatcaHttpResponse response)
```

Decode a response from `ZatcaClient.send`. A body that is not complete is a network error, unless the status says enough.

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
