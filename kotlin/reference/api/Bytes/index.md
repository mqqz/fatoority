[All types](https://docs.fatoority.com/kotlin/reference/api/)

# Bytes

Source: https://docs.fatoority.com/kotlin/reference/api/Bytes/

Binary output owned by the library.

```kotlin
class Bytes : AutoCloseable
```

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.

### `toByteArray`

```kotlin
fun toByteArray(): ByteArray
```

Returns a copy of the bytes. The array is independent of this owner and stays valid after it is closed.
