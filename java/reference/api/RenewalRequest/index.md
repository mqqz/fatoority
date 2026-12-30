[All types](https://docs.fatoority.com/java/reference/api/)

# RenewalRequest

Source: https://docs.fatoority.com/java/reference/api/RenewalRequest/

Owned request and decoding context; contains credentials.

```java
class RenewalRequest implements AutoCloseable
```

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `getMethod`

```java
String getMethod()
```

### `getUrl`

```java
String getUrl()
```

### `getHeadersJson`

```java
String getHeadersJson()
```

### `getEnv`

```java
Environment getEnv()
```

The environment of this request. Store it with the response to decode that later with `RenewalOutcome`.

### `body`

```java
Bytes body()
```

### `decode`

```java
RenewalOutcome decode(int status, byte[] body)
```

Deprecated: Decode the whole HTTP response. A status and a body do not say if a part is missing, or how long to wait.

### `decodeResponse`

```java
RenewalOutcome decodeResponse(ZatcaHttpResponse response)
```

Decode a response from `ZatcaClient.send`. A body that is not complete is a network error, unless the status says enough.
