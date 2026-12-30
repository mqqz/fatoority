[All types](https://docs.fatoority.com/kotlin/reference/api/)

# ZatcaFindingData

Source: https://docs.fatoority.com/kotlin/reference/api/ZatcaFindingData/

One validation finding with its source assertion, when applicable.

Plain data copied from `ZatcaFinding`, with nothing to close.

## Properties

| Property | Description |
| --- | --- |
| `assertionSite: String?` | Rule assertion that produced the finding, for business-rule findings. |
| `layer: ValidationLayer` | The kind of check that produced the finding. |
| `code: String` | Library-owned rule identifier, independent of message wording. |
| `severity: Severity` | Whether the finding makes the invoice invalid. |
| `message: String` | Human-readable text; the wording is not a stable API. |
| `locationKind: ValidationLocationKind?` | The kind of location, or null when the source cannot locate the finding. |
| `locationPath: String?` | The field path or XPath, or null for other location kinds. |
| `locationLine: Long?` | One-based XML line, or null when the location is not XML coordinates. |
| `locationColumn: Long?` | One-based XML column, or null when unknown. |
