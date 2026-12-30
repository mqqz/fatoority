[All types](https://docs.fatoority.com/java/reference/api/)

# AllowanceChargeData

Source: https://docs.fatoority.com/java/reference/api/AllowanceChargeData/

A document-level discount or charge with its own VAT treatment.

Plain data copied from `AllowanceCharge`, with nothing to close.

## Methods

### `hasVatRate`

```java
boolean hasVatRate()
```

Whether the XML states the VAT rate.

### `getBaseAmount`

```java
BigDecimal getBaseAmount()
```

The amount the percentage applies to, or null for a fixed amount.

### `getPercentage`

```java
BigDecimal getPercentage()
```

The percentage, or null for a fixed amount.

### `getKind`

```java
AdjustmentKind getKind()
```

Whether this is a discount or a charge.

### `getAmount`

```java
BigDecimal getAmount()
```

The amount, excluding VAT.

### `getRate`

```java
BigDecimal getRate()
```

The VAT rate in percent.

### `getCategory`

```java
VatCategory getCategory()
```

The VAT category.

### `getTaxCategoryCount`

```java
int getTaxCategoryCount()
```

How many identical tax categories the XML repeats, normally 1.

### `getReason`

```java
String getReason()
```

The reason as text.

### `getReasonCode`

```java
String getReasonCode()
```

The reason code, such as `95` for a discount.

### `getExemption`

```java
TaxExemptionData getExemption()
```

Why VAT does not apply. Empty for a standard-rated entry.
