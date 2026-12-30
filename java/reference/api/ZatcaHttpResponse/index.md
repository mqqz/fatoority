[All types](https://docs.fatoority.com/java/reference/api/)

# ZatcaHttpResponse

Source: https://docs.fatoority.com/java/reference/api/ZatcaHttpResponse/

An HTTP response as it arrived, before it is decoded. Store its status and body, with the operation or environment of the request, to decode it again later.

The body can have an invoice, or the token and secret of new credentials, so protect it and keep it out of your logs.

```java
class ZatcaHttpResponse implements AutoCloseable
```

## Create

### `create`

```java
static ZatcaHttpResponse create(int status, Map headers, byte[] body)
static ZatcaHttpResponse create(
    int status,
    Map headers,
    byte[] body,
    boolean isComplete,
    long exceededLimit
)
```

A response that you received with your own HTTP client or stored, or for a test. Pass it
to `decodeResponse` of the request, or of `ValidationResponse`, `ComplianceCsid`,
`ProductionCsid` or `RenewalOutcome`. With its headers, an exception has `FatooraException.retryAfter`.

- `headers`: The values of each header, such as `response.headers().map()` of the Java
  HTTP client or `response.headers.toMultimap()` of OkHttp. The null key that
  `HttpURLConnection` has for the status line is left out.
- `isComplete`: Set this to `false` if part of the body is missing, because the connection
  broke, for example.
- `exceededLimit`: The limit in bytes, if the body was not read to the end because it is
  larger: the `exceededLimit` of a response that you stored. The response is not complete then.

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `getStatus`

```java
int getStatus()
```

The HTTP status.

### `getHeadersJson`

```java
String getHeadersJson()
```

Every header, as a JSON list of name and value pairs.

### `isComplete`

```java
boolean isComplete()
```

Whether the whole body was read. It is not if the connection broke, the request timed out or the body is larger than the limit. If you store an incomplete response, store that it is incomplete too.

### `getExceededLimit`

```java
long getExceededLimit()
```

The limit in bytes, if the body was not read to the end because it is larger than that, or null: for a complete body and for one that broke off. Store it with an incomplete response, because the two give different errors.

### `getRetryAfter`

```java
Duration getRetryAfter()
```

How long the server asks you to wait, from the `Retry-After` header, or `null` when it does not say.

### `header`

```java
String header(String name)
```

The first header with this name, in any case, or null when there is none.

### `body`

```java
Bytes body()
```

The exact bytes of the body, or those that arrived if it is not complete.
