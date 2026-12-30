[All types](https://docs.fatoority.com/csharp/reference/api/)

# ZatcaFinding

Source: https://docs.fatoority.com/csharp/reference/api/ZatcaFinding/

One rule finding.

```csharp
public class ZatcaFinding : IDisposable
```

## Properties

| Property |
| --- |
| `string? AssertionSite { get; }` Rule assertion that produced the finding, for business-rule findings. |
| `ValidationLayer Layer { get; }` |
| `string Code { get; }` Library-owned rule identifier, independent of message wording. |
| `Severity Severity { get; }` |
| `string Message { get; }` Human-readable text; the wording is not a stable API. |
| `ValidationLocationKind? LocationKind { get; }` |
| `string? LocationPath { get; }` |
| `uint? LocationLine { get; }` |
| `uint? LocationColumn { get; }` |

## Methods

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
