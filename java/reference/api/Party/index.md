[All types](https://docs.fatoority.com/java/reference/api/)

# Party

Source: https://docs.fatoority.com/java/reference/api/Party/

A seller or buyer.

```java
class Party implements AutoCloseable
```

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `getIdentifiers`

```java
List<OtherIdData> getIdentifiers()
```

Identifiers other than the VAT number.

The items are copies: they stay valid after `close`, and have nothing to close.

### `getIdentifiersLen`

```java
BigInteger getIdentifiersLen()
```

Deprecated: use `getIdentifiers()`.

### `getName`

```java
String getName()
```

### `identifier`

```java
OtherId identifier(BigInteger index)
```

Deprecated: use `getIdentifiers()`.

### `address`

```java
Address address()
```

### `vatId`

```java
VatId vatId()
```

### `otherId`

```java
OtherId otherId()
```
