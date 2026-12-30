[All types](https://docs.fatoority.com/java/reference/api/)

# BytesList

Source: https://docs.fatoority.com/java/reference/api/BytesList/

A list of binary values.

```java
class BytesList implements AutoCloseable
```

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `len`

```java
BigInteger len()
```

Deprecated: use `toList()`.

### `isEmpty`

```java
boolean isEmpty()
```

### `get`

```java
Bytes get(BigInteger index)
```

Deprecated: use `toList()`.

### `toList`

```java
List<byte[]> toList()
```

Copy all the values. The arrays stay valid after `close`.
