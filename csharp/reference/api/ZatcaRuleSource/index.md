[All types](https://docs.fatoority.com/csharp/reference/api/)

# ZatcaRuleSource

Source: https://docs.fatoority.com/csharp/reference/api/ZatcaRuleSource/

Identifies the pinned rule file a stage used.

```csharp
public class ZatcaRuleSource : IDisposable
```

## Properties

| Property | Description |
| --- | --- |
| `string Stylesheet { get; }` | File name of the upstream rule stylesheet. |
| `string Sha256 { get; }` | Hex SHA-256 digest of the pinned stylesheet. |

## Methods

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
