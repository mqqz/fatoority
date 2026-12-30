[All types](https://docs.fatoority.com/java/reference/api/)

# Bytes

Source: https://docs.fatoority.com/java/reference/api/Bytes/

Binary output owned by the library.

```java
class Bytes implements AutoCloseable
```

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `toByteArray`

```java
byte[] toByteArray()
```

Returns a copy of the bytes. The array is independent of this owner and stays valid after it is closed.
