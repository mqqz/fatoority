[All types](https://docs.fatoority.com/kotlin/reference/api/)

# Party

Source: https://docs.fatoority.com/kotlin/reference/api/Party/

A seller or buyer.

```kotlin
class Party : AutoCloseable
```

## Properties

| Property | Description |
| --- | --- |
| `identifiers: List<OtherIdData>` | Identifiers other than the VAT number. The items are copies: they stay valid after `close`, and have nothing to close. |
| `identifiersLen: BigInteger` | Deprecated: use `identifiers`. |
| `name: String` |  |

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.

### `identifier`

```kotlin
fun identifier(index: BigInteger): OtherId
```

Deprecated: use `identifiers`.

### `address`

```kotlin
fun address(): Address?
```

### `vatId`

```kotlin
fun vatId(): VatId?
```

### `otherId`

```kotlin
fun otherId(): OtherId?
```
