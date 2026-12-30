[All types](https://docs.fatoority.com/csharp/reference/api/)

# InvoiceRequest

Source: https://docs.fatoority.com/csharp/reference/api/InvoiceRequest/

A prepared invoice request, to send with your own HTTP client.

```csharp
public class InvoiceRequest : IDisposable
```

## Properties

| Property |
| --- |
| `string Method { get; }` |
| `string Url { get; }` |
| `string HeadersJson { get; }` |
| `InvoiceOperation Operation { get; }` The operation of this request. Store it with the response to decode that later with `ValidationResponse`. |

## Methods

### `Body`

```csharp
Bytes Body()
```

### `Decode`

```csharp
ValidationResponse Decode(ushort status, byte[] body)
```

Deprecated: Decode the whole HTTP response. A status and a body do not say if a part is missing, or how long to wait.

### `DecodeResponse`

```csharp
ValidationResponse DecodeResponse(ZatcaHttpResponse response)
```

Decode a response from `ZatcaClient.send`. A body that is not complete is a network error, unless the status says enough.

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
