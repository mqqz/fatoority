[All types](https://docs.fatoority.com/java/reference/api/)

# ProductionCsid

Source: https://docs.fatoority.com/java/reference/api/ProductionCsid/

Production-type credentials, used for reporting and clearance.

```java
class ProductionCsid implements AutoCloseable
```

## Create

### `create`

```java
static ProductionCsid create(
    Environment environment,
    String requestId,
    String token,
    String secret
)
```

### `decodeResponse`

```java
static ProductionCsid decodeResponse(
    Environment environment,
    ZatcaHttpResponse response
)
```

Decode the response to a first request for production credentials, for example one stored before a restart, with `ZatcaHttpResponse.create`. Decode a renewal with `RenewalOutcome.decodeResponse` instead.

The result is the same as from the client or the prepared request. `environment` is the one the request went to: the response does not say it. The body has the token and secret, so protect it like the credentials.

Throws `NetworkException` if the body has the credentials and is not complete.

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `getEnv`

```java
Environment getEnv()
```

### `getRequestId`

```java
String getRequestId()
```

### `getBinarySecurityToken`

```java
String getBinarySecurityToken()
```

### `getSecret`

```java
String getSecret()
```

### `certificate`

```java
Certificate certificate()
```

The certificate in the binary security token, to sign invoices with or to check its expiry.
