[All types](https://docs.fatoority.com/java/reference/api/)

# TaxExemption

Source: https://docs.fatoority.com/java/reference/api/TaxExemption/

Why a line or VAT group is exempt or zero-rated.

```java
class TaxExemption implements AutoCloseable
```

## Create

### `create`

```java
static TaxExemption create()
static TaxExemption create(String code, String reason)
```

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `getReasonCode`

```java
String getReasonCode()
```

### `getReason`

```java
String getReason()
```
