[All types](https://docs.fatoority.com/java/reference/api/)

# Adjustment

Source: https://docs.fatoority.com/java/reference/api/Adjustment/

A discount or surcharge, as an amount or a percentage of a base.

```java
class Adjustment implements AutoCloseable
```

## Create

### `amount`

```java
static Adjustment amount(BigDecimal value)
```

### `percentOf`

```java
static Adjustment percentOf(BigDecimal base, BigDecimal percent)
```

Create an adjustment of `percent` percent of `base`.

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `getValue`

```java
BigDecimal getValue()
```

### `getBaseAmount`

```java
BigDecimal getBaseAmount()
```

### `getPercentage`

```java
BigDecimal getPercentage()
```

### `getReason`

```java
String getReason()
```

### `getReasonCode`

```java
String getReasonCode()
```

### `suppliedAmount`

```java
Adjustment suppliedAmount(BigDecimal value)
```

Return a copy with an explicit amount, checked against the percentage calculation.

### `withReason`

```java
Adjustment withReason()
Adjustment withReason(String reason, String code)
```
