[All types](https://docs.fatoority.com/csharp/reference/api/)

# Adjustment

Source: https://docs.fatoority.com/csharp/reference/api/Adjustment/

A discount or surcharge, as an amount or a percentage of a base.

```csharp
public class Adjustment : IDisposable
```

## Create

### `Amount`

```csharp
static Adjustment Amount(decimal value)
```

### `PercentOf`

```csharp
static Adjustment PercentOf(decimal @base, decimal percent)
```

Create an adjustment of `percent` percent of `base`.

## Properties

| Property |
| --- |
| `decimal Value { get; }` |
| `decimal? BaseAmount { get; }` |
| `decimal? Percentage { get; }` |
| `string? Reason { get; }` |
| `string? ReasonCode { get; }` |

## Methods

### `SuppliedAmount`

```csharp
Adjustment SuppliedAmount(decimal value)
```

Return a copy with an explicit amount, checked against the percentage calculation.

### `WithReason`

```csharp
Adjustment WithReason(string? reason = null, string? code = null)
```

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
