[All types](https://docs.fatoority.com/csharp/reference/api/)

# IssuanceReport

Source: https://docs.fatoority.com/csharp/reference/api/IssuanceReport/

```csharp
public class IssuanceReport : IDisposable
```

## Properties

| Property | Description |
| --- | --- |
| `IssuanceOutcome Outcome { get; }` | The verdict on the whole run. |
| `IReadOnlyList<ZatcaFindingData> AdditionalFindings { get; }` | Findings of the checks that the profile does not have, about the counter and the certificate. The items are copies: they stay valid after `Dispose`, and have nothing to dispose. |

## Methods

### `ProfileReport`

```csharp
ZatcaValidationReport ProfileReport()
```

The report of the ZATCA profile alone, as from `Xml.validateZatca`. It is not the verdict: it can be valid in a rejected run, when only the counter or the certificate is wrong.

### `ToJson`

```csharp
string ToJson()
```

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
