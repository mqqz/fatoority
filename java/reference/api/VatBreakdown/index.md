[All types](https://docs.fatoority.com/java/reference/api/)

# VatBreakdown

Source: https://docs.fatoority.com/java/reference/api/VatBreakdown/

Taxable amount and VAT for one category and rate.

```java
class VatBreakdown implements AutoCloseable
```

## Create

### `create`

```java
static VatBreakdown create(
    VatCategory category,
    BigDecimal rate,
    BigDecimal taxableAmount,
    BigDecimal taxAmount,
    TaxExemption exemption
)
```

### `create`

```java
static VatBreakdown create(
    VatCategory category,
    BigDecimal rate,
    BigDecimal taxableAmount,
    BigDecimal taxAmount,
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

### `getCategory`

```java
VatCategory getCategory()
```

### `getRate`

```java
BigDecimal getRate()
```

### `getTaxableAmount`

```java
BigDecimal getTaxableAmount()
```

### `getTaxAmount`

```java
BigDecimal getTaxAmount()
```

### `omitVatRate`

```java
VatBreakdown omitVatRate()
```

### `exemption`

```java
TaxExemption exemption()
```
