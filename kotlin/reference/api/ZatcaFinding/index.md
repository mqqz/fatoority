[All types](https://docs.fatoority.com/kotlin/reference/api/)

# ZatcaFinding

Source: https://docs.fatoority.com/kotlin/reference/api/ZatcaFinding/

One validation finding with its source assertion, when applicable.

```kotlin
class ZatcaFinding : AutoCloseable
```

## Properties

| Property | Description |
| --- | --- |
| `assertionSite: String?` | Rule assertion that produced the finding, for business-rule findings. |
| `layer: ValidationLayer` |  |
| `code: String` | Library-owned rule identifier, independent of message wording. |
| `severity: Severity` |  |
| `message: String` | Human-readable text; the wording is not a stable API. |
| `locationKind: ValidationLocationKind?` | The kind of location, or null when the source cannot locate the finding. |
| `locationPath: String?` | The field path or XPath, or null for other location kinds. |
| `locationLine: Long?` | One-based XML line, or null when the location is not XML coordinates. |
| `locationColumn: Long?` | One-based XML column, or null when unknown. |

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.
