[All types](https://docs.fatoority.com/java/reference/api/)

# AdjustmentData

Source: https://docs.fatoority.com/java/reference/api/AdjustmentData/

A discount or charge: a fixed amount, or a percentage of a base amount.

Plain data copied from `Adjustment`, with nothing to close.

## Methods

### `getValue`

```java
BigDecimal getValue()
```

The adjustment amount, rounded to two decimals when it is a percentage.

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

### `getReason`

```java
String getReason()
```

The reason as text, such as `Loyalty discount`.

### `getReasonCode`

```java
String getReasonCode()
```

The reason code, such as `95` for a discount.
