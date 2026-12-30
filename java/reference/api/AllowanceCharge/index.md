[All types](https://docs.fatoority.com/java/reference/api/)

# AllowanceCharge

Source: https://docs.fatoority.com/java/reference/api/AllowanceCharge/

A document-level discount or surcharge with its VAT category and rate.

```java
class AllowanceCharge implements AutoCloseable
```

## Create

### `create`

```java
static AllowanceCharge create(
    AdjustmentKind kind,
    BigDecimal amount,
    String reason,
    String reasonCode,
    VatCategory category,
    BigDecimal rate,
    TaxExemption exemption
)
```

### `create`

```java
static AllowanceCharge create(
    AdjustmentKind kind,
    BigDecimal amount,
    String reason,
    String reasonCode,
    VatCategory category,
    BigDecimal rate,
    TaxExemptionData exemption
)
```

Like the other `create`, for a copy of `TaxExemption`, such as an item of a list.

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `hasVatRate`

```java
boolean hasVatRate()
```

### `getBaseAmount`

```java
BigDecimal getBaseAmount()
```

### `getPercentage`

```java
BigDecimal getPercentage()
```

### `getKind`

```java
AdjustmentKind getKind()
```

### `getAmount`

```java
BigDecimal getAmount()
```

### `getRate`

```java
BigDecimal getRate()
```

### `getCategory`

```java
VatCategory getCategory()
```

### `getTaxCategoryCount`

```java
BigInteger getTaxCategoryCount()
```

### `getReason`

```java
String getReason()
```

### `getReasonCode`

```java
String getReasonCode()
```

### `omitVatRate`

```java
AllowanceCharge omitVatRate()
```

### `withPercentage`

```java
AllowanceCharge withPercentage(BigDecimal base, BigDecimal percent)
```

Retain this adjustment's metadata and check its percentage calculation.

### `withTaxCategoryCount`

```java
AllowanceCharge withTaxCategoryCount(BigInteger count)
```

Return an independent adjustment with the given number of identical tax classifications.

### `exemption`

```java
TaxExemption exemption()
```
