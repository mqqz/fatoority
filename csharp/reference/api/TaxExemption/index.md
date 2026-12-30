[All types](https://docs.fatoority.com/csharp/reference/api/)

# TaxExemption

Source: https://docs.fatoority.com/csharp/reference/api/TaxExemption/

Why a line or VAT group is exempt or zero-rated.

```csharp
public class TaxExemption : IDisposable
```

## Create

### `Create`

```csharp
static TaxExemption Create(string? code = null, string? reason = null)
```

## Properties

| Property |
| --- |
| `string? ReasonCode { get; }` |
| `string? Reason { get; }` |

## Methods

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
