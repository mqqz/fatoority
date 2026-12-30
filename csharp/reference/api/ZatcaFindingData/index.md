[All types](https://docs.fatoority.com/csharp/reference/api/)

# ZatcaFindingData

Source: https://docs.fatoority.com/csharp/reference/api/ZatcaFindingData/

One validation finding with its source assertion, when applicable.

Plain data copied from `ZatcaFinding`, with nothing to dispose.

```csharp
public sealed record ZatcaFindingData
```

## Properties

| Property | Description |
| --- | --- |
| `string? AssertionSite { get; }` | Rule assertion that produced the finding, for business-rule findings. |
| `ValidationLayer Layer { get; }` | The kind of check that produced the finding. |
| `string Code { get; }` | Library-owned rule identifier, independent of message wording. |
| `Severity Severity { get; }` | Whether the finding makes the invoice invalid. |
| `string Message { get; }` | Human-readable text; the wording is not a stable API. |
| `ValidationLocationKind? LocationKind { get; }` | The kind of location, or `null` when the source cannot locate the finding. |
| `string? LocationPath { get; }` | The field path or XPath, or `null` for other location kinds. |
| `uint? LocationLine { get; }` | One-based XML line, or `null` when the location is not XML coordinates. |
| `uint? LocationColumn { get; }` | One-based XML column, or `null` when unknown. |
