[All types](https://docs.fatoority.com/csharp/reference/api/)

# ZatcaRuleSourceData

Source: https://docs.fatoority.com/csharp/reference/api/ZatcaRuleSourceData/

Pinned upstream rule source of a business-rule stage.

Plain data copied from `ZatcaRuleSource`, with nothing to dispose.

```csharp
public sealed record ZatcaRuleSourceData
```

## Properties

| Property | Description |
| --- | --- |
| `string Stylesheet { get; }` | File name of the upstream rule stylesheet. |
| `string Sha256 { get; }` | Hex SHA-256 digest of the pinned stylesheet. |
