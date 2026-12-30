[All types](https://docs.fatoority.com/csharp/reference/api/)

# OtherIdData

Source: https://docs.fatoority.com/csharp/reference/api/OtherIdData/

An identifier other than a VAT number.

Plain data copied from `OtherId`, with nothing to dispose.

```csharp
public sealed record OtherIdData
```

## Properties

| Property | Description |
| --- | --- |
| `string Value { get; }` | The identifier. |
| `string? Scheme { get; }` | What kind of identifier this is, such as `CRN` for a commercial registration number. |
