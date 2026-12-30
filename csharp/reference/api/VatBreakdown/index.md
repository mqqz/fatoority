[All types](https://docs.fatoority.com/csharp/reference/api/)

# VatBreakdown

Source: https://docs.fatoority.com/csharp/reference/api/VatBreakdown/

Taxable amount and VAT for one category and rate.

```csharp
public class VatBreakdown : IDisposable
```

## Create

### `Create`

```csharp
static VatBreakdown Create(
    VatCategory category,
    decimal rate,
    decimal taxableAmount,
    decimal taxAmount,
    TaxExemption exemption
)
```

### `Create`

```csharp
static VatBreakdown Create(
    VatCategory category,
    decimal rate,
    decimal taxableAmount,
    decimal taxAmount,
    TaxExemptionData exemption
)
```

Like the other `Create`, for a copy of `TaxExemption`, such as an item of a list.

## Properties

| Property |
| --- |
| `bool HasVatRate { get; }` |
| `VatCategory Category { get; }` |
| `decimal Rate { get; }` |
| `decimal TaxableAmount { get; }` |
| `decimal TaxAmount { get; }` |

## Methods

### `OmitVatRate`

```csharp
VatBreakdown OmitVatRate()
```

### `Exemption`

```csharp
TaxExemption Exemption()
```

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
