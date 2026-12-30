[All types](https://docs.fatoority.com/kotlin/reference/api/)

# BytesList

Source: https://docs.fatoority.com/kotlin/reference/api/BytesList/

A list of binary values.

```kotlin
class BytesList : AutoCloseable
```

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.

### `len`

```kotlin
fun len(): BigInteger
```

Deprecated: use `toList()`.

### `isEmpty`

```kotlin
fun isEmpty(): Boolean
```

### `get`

```kotlin
fun get(index: BigInteger): Bytes
```

Deprecated: use `toList()`.

### `toList`

```kotlin
fun toList(): List<ByteArray>
```

Copy all the values. The arrays stay valid after `close`.
