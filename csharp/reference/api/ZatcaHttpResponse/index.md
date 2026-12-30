[All types](https://docs.fatoority.com/csharp/reference/api/)

# ZatcaHttpResponse

Source: https://docs.fatoority.com/csharp/reference/api/ZatcaHttpResponse/

An HTTP response before it is decoded: as it arrived from `ZatcaClient.Send`, or your own. Store its status and body, with the operation or environment of the request, to decode it again later.

The body can have an invoice, or the token and secret of new credentials, so protect it and keep it out of your logs. Store `IsComplete` too. It is false if the connection broke, the request timed out or the body is larger than the limit. In that last case `ExceededLimit` has the limit: store it as well, because the error is another one.

```csharp
public class ZatcaHttpResponse : IDisposable
```

## Create

### `Create`

```csharp
static ZatcaHttpResponse Create(
    ushort status,
    IEnumerable<KeyValuePair<string, IEnumerable<string>>> headers,
    byte[] body,
    bool isComplete = true,
    long? exceededLimit = null
)
```

A response that you received with your own HTTP client or stored, or for a test. Pass it to `DecodeResponse` of the request, or of `ValidationResponse`, `ComplianceCsid`, `ProductionCsid` or `RenewalOutcome`. With its headers, an exception has `FatooraException.RetryAfter`.

## Properties

| Property |
| --- |
| `ushort Status { get; }` |
| `string HeadersJson { get; }` |
| `bool IsComplete { get; }` |
| `long? ExceededLimit { get; }` The limit in bytes, if the body was not read to the end because it is larger, or `null`: for a complete body and for one that broke off. The two give different exceptions. A body that broke off can be asked for again, and one above the limit comes again until you raise `ZatcaClientOptions.MaxResponseBytes`. So store this with an incomplete response. |
| `TimeSpan? RetryAfter { get; }` How long the server asks you to wait, from the `Retry-After` header, or `null` when it does not say. |

## Methods

### `Header`

```csharp
string? Header(string name)
```

### `Body`

```csharp
Bytes Body()
```

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
