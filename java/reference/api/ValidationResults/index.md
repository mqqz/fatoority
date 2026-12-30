[All types](https://docs.fatoority.com/java/reference/api/)

# ValidationResults

Source: https://docs.fatoority.com/java/reference/api/ValidationResults/

The messages in a ZATCA response.

```java
class ValidationResults implements AutoCloseable
```

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `getStatus`

```java
ValidationStatus getStatus()
```

The parsed overall status, or null when the response has none.

### `getStatusRaw`

```java
String getStatusRaw()
```

The overall status exactly as ZATCA sent it, or null when absent.

### `getInfos`

```java
List<ValidationMessageData> getInfos()
```

Information that needs no action.

The items are copies: they stay valid after `close`, and have nothing to close.

### `getInfoLen`

```java
BigInteger getInfoLen()
```

Deprecated: use `getInfos()`.

### `getWarnings`

```java
List<ValidationMessageData> getWarnings()
```

Problems that did not make ZATCA reject the invoice.

The items are copies: they stay valid after `close`, and have nothing to close.

### `getWarningLen`

```java
BigInteger getWarningLen()
```

Deprecated: use `getWarnings()`.

### `getErrors`

```java
List<ValidationMessageData> getErrors()
```

Problems that made ZATCA reject the invoice.

The items are copies: they stay valid after `close`, and have nothing to close.

### `getErrorLen`

```java
BigInteger getErrorLen()
```

Deprecated: use `getErrors()`.

### `infoMessage`

```java
ValidationMessage infoMessage(BigInteger index)
```

Deprecated: use `getInfos()`.

### `warningMessage`

```java
ValidationMessage warningMessage(BigInteger index)
```

Deprecated: use `getWarnings()`.

### `errorMessage`

```java
ValidationMessage errorMessage(BigInteger index)
```

Deprecated: use `getErrors()`.
