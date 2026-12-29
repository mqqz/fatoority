---
title: C# and .NET Package Reference
description: How the Fatoority NuGet package works. Supported platforms, .NET types, disposal, timeouts, and async requests with HttpClient.
---

# C# package

The package is `Fatoority`, and the namespace is `Fatoora`. It needs .NET 8 or later. .NET
Framework is not supported.

## Platforms

| Runtime identifier | Platform |
| --- | --- |
| `linux-x64` | Linux on x86-64, with glibc 2.28 or later. Alpine is not supported. |
| `win-x64` | Windows on x86-64 |
| `osx-arm64` | macOS on Apple silicon |

NuGet puts the native library in the right place for you. Windows also needs the
[Microsoft Visual C++ runtime](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist)
for x64. Many computers have it already.

## Values

| Value | C# type |
| --- | --- |
| Amount, quantity or rate | `decimal`. Trailing zeros are dropped, so `1.50m` reads back as `1.5m`. The two are equal. |
| Invoice counter | `ulong` |
| Bytes, as input | `byte[]` |
| Bytes, as output | `Bytes`. `ToArray()` gives you a copy. |
| Optional value | `null` when it is missing. An empty string is not missing. |
| Invoice flags | `byte`. Combine flags with `|`, such as `(byte)InvoiceFlag.Export | (byte)InvoiceFlag.Summary`. |

The outcome of a request is `InvoiceOutcome.Accepted`, `Rejected`, `Duplicate` or `Unknown`.

A status in a ZATCA response is `null` when it is missing, and `Unknown` when this version does
not know it. Then the property that ends in `Raw`, such as `ReportingStatusRaw`, has ZATCA's
text.

Simple values are properties, such as `invoice.Xml`. Anything that returns another object is a
method, such as `signed.Totals()` or `response.ValidationResults()`. [Lists](invoice-model.md#lists) are
properties too, such as `results.Warnings`.

## Disposing objects

Almost every object holds memory outside .NET. Dispose them all with `using`, also the ones you
get from a method. The items of a list are plain records and have nothing to dispose:

```csharp
using var key = SigningKey.Generate();
using var bytes = key.ToDer();
byte[] der = bytes.ToArray();
```

Disposing twice is safe. Using an object after that throws `ObjectDisposedException`. What you
got from an object stays valid when you dispose the object itself. Disposing a key does not
wipe the copies you made of it, and does not promise to wipe the key itself from memory.

`builder.Build()`, `signer.Sign(invoice)` and `signed.IntoXml()` use up the object, even when
they fail. Using it again throws `InvalidInputException`, so start with a new one.

## Threads

Several threads can read one object at the same time, and can sign with one `InvoiceSigner`, so
one signer is enough for a whole application. Give each thread its own builder and invoice. A
call that changes an object or uses it up cannot run together with another call on that object:
one of the two throws `InvalidOperationException`.

## API requests

Calls block the thread and time out after 60 seconds. Set another limit like this:

```csharp
using var client = ZatcaClient.Create(config, new ZatcaClientOptions
{
    Timeout = TimeSpan.FromSeconds(30),
});
```

A request that takes longer throws `NetworkException`. `Timeout.InfiniteTimeSpan` is not
allowed. For a proxy, your own test server and more, see [client settings](api-client.md#client-settings).

### Prepared requests

For `async` code, or to cancel a request, prepare it and send it with your own `HttpClient`.
Each method has a version that starts with `Prepare`, such as `PrepareReportSimplifiedInvoice`,
with the same arguments:

| Member | Value |
| --- | --- |
| `Method`, `Url` | `string` |
| `HeadersJson` | A JSON list of name and value pairs. They contain your credentials, so do not log them. |
| `Body()` | `Bytes`. Copy them with `ToArray()`. |
| `DecodeResponse(response)` | The credentials or the response. It throws for a refused request. |

```csharp
using var request = client.PrepareReportSimplifiedInvoice(invoice, credentials);
using var message = new HttpRequestMessage(new HttpMethod(request.Method), request.Url);
using (var body = request.Body())
    message.Content = new ByteArrayContent(body.ToArray());
foreach (var header in JsonSerializer.Deserialize<string[][]>(request.HeadersJson)!)
    if (!message.Headers.TryAddWithoutValidation(header[0], header[1]))
        message.Content.Headers.TryAddWithoutValidation(header[0], header[1]);
using var answer = await http.SendAsync(message, cancellationToken);
using var response = ZatcaHttpResponse.Create(
    (ushort)answer.StatusCode, answer.Headers, await answer.Content.ReadAsByteArrayAsync(cancellationToken));
using var result = request.DecodeResponse(response);
```

Pass every response to `DecodeResponse`, failures too. Set `AllowAutoRedirect = false` on your
`HttpClientHandler`. For a full example, see [ASP.NET Core](../guides/aspnet-core.md).
