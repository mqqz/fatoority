[All types](https://docs.fatoority.com/csharp/reference/api/)

# InvoiceBuilder

Source: https://docs.fatoority.com/csharp/reference/api/InvoiceBuilder/

Collects invoice fields and lines, then calculates totals and VAT when you build.

```csharp
public class InvoiceBuilder : IDisposable
```

## Create

### `NewWithReference`

```csharp
static InvoiceBuilder NewWithReference(
    InvoiceTypeKind kind,
    InvoiceSubType subtype,
    OriginalInvoiceRef reference,
    string reason
)
```

Construct a credit or debit note with a complete billing reference.

### `NewWithReference`

```csharp
static InvoiceBuilder NewWithReference(
    InvoiceTypeKind kind,
    InvoiceSubType subtype,
    OriginalInvoiceRefData reference,
    string reason
)
```

Like the other `NewWithReference`, for a copy of `OriginalInvoiceRef`, such as an item of a list.

### `Create`

```csharp
static InvoiceBuilder Create(
    InvoiceTypeKind kind,
    InvoiceSubType subtype,
    string? originalId = null,
    string? originalUuid = null,
    string? originalDate = null,
    string? reason = null
)
```

## Methods

### `AddSellerIdentifier`

```csharp
void AddSellerIdentifier(string value, string? scheme = null)
```

Add another identifier to the seller that is set.

It belongs to that seller: setting the seller again replaces it too. Fails if no seller is set yet.

### `AddBuyerIdentifier`

```csharp
void AddBuyerIdentifier(string value, string? scheme = null)
```

Add another identifier to the buyer that is set.

It belongs to that buyer: setting the buyer again replaces it too. Fails if no buyer is set yet.

### `AddVatBreakdown`

```csharp
void AddVatBreakdown(VatBreakdown value)
```

### `AddVatBreakdown`

```csharp
void AddVatBreakdown(VatBreakdownData value)
```

Like the other `AddVatBreakdown`, for a copy of `VatBreakdown`, such as an item of a list.

### `AddPaymentMeans`

```csharp
void AddPaymentMeans(PaymentMeans value)
```

### `AddPaymentMeans`

```csharp
void AddPaymentMeans(PaymentMeansData value)
```

Like the other `AddPaymentMeans`, for a copy of `PaymentMeans`, such as an item of a list.

### `AddNote`

```csharp
void AddNote(string? language, string value)
```

### `AddAllowance`

```csharp
void AddAllowance(
    Adjustment value,
    VatCategory category,
    decimal rate,
    TaxExemption exemption
)
```

Append a document-level allowance (discount).

### `AddAllowance`

```csharp
void AddAllowance(
    AdjustmentData value,
    VatCategory category,
    decimal rate,
    TaxExemptionData exemption
)
```

Like the other `AddAllowance`, for copies of `Adjustment` and `TaxExemption`, such as an item of a list.

### `AddCharge`

```csharp
void AddCharge(
    Adjustment value,
    VatCategory category,
    decimal rate,
    TaxExemption exemption
)
```

Append a document-level charge.

### `AddCharge`

```csharp
void AddCharge(
    AdjustmentData value,
    VatCategory category,
    decimal rate,
    TaxExemptionData exemption
)
```

Like the other `AddCharge`, for copies of `Adjustment` and `TaxExemption`, such as an item of a list.

### `SetBuyerWithoutAddress`

```csharp
void SetBuyerWithoutAddress(
    string name,
    string? vatId = null,
    string? otherId = null,
    string? scheme = null
)
```

### `SetPaymentInstruction`

```csharp
void SetPaymentInstruction(string instruction)
```

Sets the reason for a credit or debit note: the first note of every payment means, as ZATCA wants a note on each one (BR-KSA-17). In other invoices it only goes on the first payment means. The payment means can be added before or after this call, and their own notes follow. If a payment means already starts with the same text, it is not repeated there. Replaces the note of an earlier call and the reason given to the constructor, but no note of a payment means.

### `SetPrepaidAmount`

```csharp
void SetPrepaidAmount(decimal amount)
```

Sets the prepaid amount, which reduces the amount to pay. Not needed with prepayment lines: building adds up what they state. An amount that is set, also zero, must be equal to that sum.

### `SetPayableRoundingAmount`

```csharp
void SetPayableRoundingAmount(decimal amount)
```

### `SetDelivery`

```csharp
void SetDelivery(string? actual = null, string? latest = null)
```

### `SetTaxCurrency`

```csharp
void SetTaxCurrency(string currency, decimal amount)
```

### `AddTaxExemption`

```csharp
void AddTaxExemption(VatCategory category, decimal rate, TaxExemption exemption)
```

### `AddTaxExemption`

```csharp
void AddTaxExemption(VatCategory category, decimal rate, TaxExemptionData exemption)
```

Like the other `AddTaxExemption`, for a copy of `TaxExemption`, such as an item of a list.

### `AddAdjustment`

```csharp
void AddAdjustment(AllowanceCharge adjustment)
```

### `AddAdjustment`

```csharp
void AddAdjustment(AllowanceChargeData adjustment)
```

Like the other `AddAdjustment`, for a copy of `AllowanceCharge`, such as an item of a list.

### `AddItem`

```csharp
void AddItem(InvoiceLineItem item)
```

### `AddItem`

```csharp
void AddItem(InvoiceLineItemData item)
```

Like the other `AddItem`, for a copy of `InvoiceLineItem`, such as an item of a list.

### `AddBillingReference`

```csharp
void AddBillingReference(OriginalInvoiceRef value)
```

### `AddBillingReference`

```csharp
void AddBillingReference(OriginalInvoiceRefData value)
```

Like the other `AddBillingReference`, for a copy of `OriginalInvoiceRef`, such as an item of a list.

### `SetPurchaseOrderId`

```csharp
void SetPurchaseOrderId(string value)
```

### `SetContractId`

```csharp
void SetContractId(string value)
```

### `SetId`

```csharp
void SetId(string value)
```

### `SetUuid`

```csharp
void SetUuid(string value)
```

### `SetIssueDatetime`

```csharp
void SetIssueDatetime(string value)
```

Set the time of issue. The invoice states a `Date` in Riyadh time, and its milliseconds are dropped, not rounded. A string is Riyadh time, such as `2026-03-01T00:30:00`, which can also end with `+03:00`, or UTC, such as `2026-02-28T21:30:00Z`.

### `SetCurrency`

```csharp
void SetCurrency(string value)
```

### `SetPreviousInvoiceHash`

```csharp
void SetPreviousInvoiceHash(string value)
```

Sets the hash of the invoice issued before this one, in Base64. It is not a checksum of the previous XML file, and the builder does not check it.

### `SetInvoiceCounter`

```csharp
void SetInvoiceCounter(ulong value)
```

### `SetChainPosition`

```csharp
void SetChainPosition(ChainPosition value)
```

Set the invoice counter and the previous invoice hash together.

Building fails if either was also set on its own to another value.

### `SetVatCategory`

```csharp
void SetVatCategory(VatCategory value)
```

Deprecated: Remove the call. It has no effect: every line has its own VAT category.

### `SetFlags`

```csharp
void SetFlags(byte value)
```

### `SetSeller`

```csharp
void SetSeller(
    string name,
    Address address,
    string vatId,
    string? otherId = null,
    string? scheme = null
)
```

### `SetBuyer`

```csharp
void SetBuyer(
    string name,
    Address address,
    string? vatId = null,
    string? otherId = null,
    string? scheme = null
)
```

### `AddLineItem`

```csharp
void AddLineItem(
    string description,
    decimal quantity,
    string unitCode,
    decimal unitPrice,
    decimal vatRate,
    VatCategory category
)
```

### `Build`

```csharp
FinalizedInvoice Build()
```

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.

### `SetIssueDatetime`

```csharp
void SetIssueDatetime(DateTimeOffset value)
```

Sets the time of issue.

The invoice states the time in Riyadh time and whole seconds, whatever its offset. A fraction of a second is dropped, not rounded.

### `SetIssueDatetime`

```csharp
void SetIssueDatetime(DateTime value)
```

Sets the time of issue to a UTC or local time.

As with a `DateTimeOffset`, the invoice states the time in Riyadh time, and a fraction of a second is dropped.

Throws `ArgumentException` when the `DateTime.Kind` is `DateTimeKind.Unspecified`, as it often is for a value from a database. Say which time it is with `DateTime.SpecifyKind` or a `DateTimeOffset`.
