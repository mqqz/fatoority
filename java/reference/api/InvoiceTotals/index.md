[All types](https://docs.fatoority.com/java/reference/api/)

# InvoiceTotals

Source: https://docs.fatoority.com/java/reference/api/InvoiceTotals/

The document totals.

```java
class InvoiceTotals implements AutoCloseable
```

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `getVatBreakdown`

```java
List<VatBreakdownData> getVatBreakdown()
```

The VAT for each category and rate.

The items are copies: they stay valid after `close`, and have nothing to close.

### `getVatBreakdownLen`

```java
BigInteger getVatBreakdownLen()
```

Deprecated: use `getVatBreakdown()`.

### `getTaxInclusive`

```java
BigDecimal getTaxInclusive()
```

### `getTaxAmount`

```java
BigDecimal getTaxAmount()
```

### `getLineExtension`

```java
BigDecimal getLineExtension()
```

### `getAllowanceTotal`

```java
BigDecimal getAllowanceTotal()
```

### `getChargeTotal`

```java
BigDecimal getChargeTotal()
```

### `getTaxableAmount`

```java
BigDecimal getTaxableAmount()
```

### `getPrepaidAmount`

```java
BigDecimal getPrepaidAmount()
```

### `getPayableRoundingAmount`

```java
BigDecimal getPayableRoundingAmount()
```

### `getPayableAmount`

```java
BigDecimal getPayableAmount()
```

### `vatBreakdown`

```java
VatBreakdown vatBreakdown(BigInteger index)
```

Deprecated: use `getVatBreakdown()`.
