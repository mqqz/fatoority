[All types](https://docs.fatoority.com/csharp/reference/api/)

# AllowanceCharge

Source: https://docs.fatoority.com/csharp/reference/api/AllowanceCharge/

A document-level discount or surcharge with its VAT category and rate.

```csharp
public class AllowanceCharge : IDisposable
```

## Create

### `Create`

```csharp
static AllowanceCharge Create(
    AdjustmentKind kind,
    decimal amount,
    string? reason,
    string? reasonCode,
    VatCategory category,
    decimal rate,
    TaxExemption exemption
)
```

### `Create`

```csharp
static AllowanceCharge Create(
    AdjustmentKind kind,
    decimal amount,
    string? reason,
    string? reasonCode,
    VatCategory category,
    decimal rate,
    TaxExemptionData exemption
)
```

Like the other `Create`, for a copy of `TaxExemption`, such as an item of a list.

## Properties

| Property |
| --- |
| `bool HasVatRate { get; }` |
| `decimal? BaseAmount { get; }` |
| `decimal? Percentage { get; }` |
| `AdjustmentKind Kind { get; }` |
| `decimal Amount { get; }` |
| `decimal Rate { get; }` |
| `VatCategory Category { get; }` |
| `nuint TaxCategoryCount { get; }` |
| `string? Reason { get; }` |
| `string? ReasonCode { get; }` |

## Methods

### `OmitVatRate`

```csharp
AllowanceCharge OmitVatRate()
```

### `WithPercentage`

```csharp
AllowanceCharge WithPercentage(decimal @base, decimal percent)
```

Retain this adjustment's metadata and check its percentage calculation.

### `WithTaxCategoryCount`

```csharp
AllowanceCharge WithTaxCategoryCount(nuint count)
```

Return an independent adjustment with the given number of identical tax classifications.

### `Exemption`

```csharp
TaxExemption Exemption()
```

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
