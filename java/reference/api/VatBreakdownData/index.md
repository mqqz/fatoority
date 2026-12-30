[All types](https://docs.fatoority.com/java/reference/api/)

# VatBreakdownData

Source: https://docs.fatoority.com/java/reference/api/VatBreakdownData/

The VAT for one category and rate.

Plain data copied from `VatBreakdown`, with nothing to close.

## Methods

### `hasVatRate`

```java
boolean hasVatRate()
```

Whether the XML states the VAT rate.

### `getCategory`

```java
VatCategory getCategory()
```

The VAT category.

### `getRate`

```java
BigDecimal getRate()
```

The VAT rate in percent.

### `getTaxableAmount`

```java
BigDecimal getTaxableAmount()
```

The amount that VAT applies to.

### `getTaxAmount`

```java
BigDecimal getTaxAmount()
```

The VAT amount.

### `getExemption`

```java
TaxExemptionData getExemption()
```

Why VAT does not apply. Empty for a standard-rated amount.
