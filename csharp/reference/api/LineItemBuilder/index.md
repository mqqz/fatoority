[All types](https://docs.fatoority.com/csharp/reference/api/)

# LineItemBuilder

Source: https://docs.fatoority.com/csharp/reference/api/LineItemBuilder/

Builds one line with price bases, gross prices, allowances or charges.

```csharp
public class LineItemBuilder : IDisposable
```

## Create

### `Create`

```csharp
static LineItemBuilder Create()
```

## Methods

### `SetTaxTotalPresent`

```csharp
void SetTaxTotalPresent(bool present)
```

### `SetGrossAmountPresent`

```csharp
void SetGrossAmountPresent(bool present)
```

### `Build`

```csharp
InvoiceLineItem Build()
```

### `SetItemName`

```csharp
void SetItemName(string value)
```

### `SetInvoicedQuantityUnitCode`

```csharp
void SetInvoicedQuantityUnitCode(string value)
```

### `SetItemPriceBaseQuantityUnitCode`

```csharp
void SetItemPriceBaseQuantityUnitCode(string value)
```

### `SetId`

```csharp
void SetId(string value)
```

### `SetInvoicedQuantity`

```csharp
void SetInvoicedQuantity(decimal value)
```

### `SetItemNetPrice`

```csharp
void SetItemNetPrice(decimal value)
```

### `SetItemGrossPrice`

```csharp
void SetItemGrossPrice(decimal value)
```

### `SetItemPriceDiscount`

```csharp
void SetItemPriceDiscount(decimal value)
```

### `SetItemPriceBaseQuantity`

```csharp
void SetItemPriceBaseQuantity(decimal value)
```

### `SetLineNetAmount`

```csharp
void SetLineNetAmount(decimal value)
```

### `SetLineVatAmount`

```csharp
void SetLineVatAmount(decimal value)
```

### `SetLineAmountWithVat`

```csharp
void SetLineAmountWithVat(decimal value)
```

### `SetVatRate`

```csharp
void SetVatRate(decimal value)
```

### `SetVatCategory`

```csharp
void SetVatCategory(VatCategory value)
```

### `SetExemption`

```csharp
void SetExemption(TaxExemption value)
```

### `SetExemption`

```csharp
void SetExemption(TaxExemptionData value)
```

Like the other `SetExemption`, for a copy of `TaxExemption`, such as an item of a list.

### `AddAllowance`

```csharp
void AddAllowance(Adjustment value)
```

### `AddAllowance`

```csharp
void AddAllowance(AdjustmentData value)
```

Like the other `AddAllowance`, for a copy of `Adjustment`, such as an item of a list.

### `AddCharge`

```csharp
void AddCharge(Adjustment value)
```

### `AddCharge`

```csharp
void AddCharge(AdjustmentData value)
```

Like the other `AddCharge`, for a copy of `Adjustment`, such as an item of a list.

### `AddDocumentReference`

```csharp
void AddDocumentReference(OriginalInvoiceRef value)
```

### `AddDocumentReference`

```csharp
void AddDocumentReference(OriginalInvoiceRefData value)
```

Like the other `AddDocumentReference`, for a copy of `OriginalInvoiceRef`, such as an item of a list.

### `AddTaxSubtotal`

```csharp
void AddTaxSubtotal(VatBreakdown value)
```

### `AddTaxSubtotal`

```csharp
void AddTaxSubtotal(VatBreakdownData value)
```

Like the other `AddTaxSubtotal`, for a copy of `VatBreakdown`, such as an item of a list.

### `SetItemSellerIdentifier`

```csharp
void SetItemSellerIdentifier(string value, string? scheme = null)
```

### `SetItemBuyerIdentifier`

```csharp
void SetItemBuyerIdentifier(string value, string? scheme = null)
```

### `SetItemStandardIdentifier`

```csharp
void SetItemStandardIdentifier(string value, string? scheme = null)
```

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
