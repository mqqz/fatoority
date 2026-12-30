[All types](https://docs.fatoority.com/kotlin/reference/api/)

# ProductionRequest

Source: https://docs.fatoority.com/kotlin/reference/api/ProductionRequest/

Owned request and decoding context; contains credentials.

```kotlin
class ProductionRequest : AutoCloseable
```

## Properties

| Property |
| --- |
| `method: String` |
| `url: String` |
| `headersJson: String` |
| `env: Environment` The environment of this request. Store it with the response to decode that later with `ProductionCsid`. |

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.

### `body`

```kotlin
fun body(): Bytes
```

### `decode`

```kotlin
fun decode(status: Int, body: ByteArray): ProductionCsid
```

Deprecated: Decode the whole HTTP response. A status and a body do not say if a part is missing, or how long to wait.

### `decodeResponse`

```kotlin
fun decodeResponse(response: ZatcaHttpResponse): ProductionCsid
```

Decode a response from `ZatcaClient.send`. A body that is not complete is a network error, unless the status says enough.
