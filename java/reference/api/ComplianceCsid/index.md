[All types](https://docs.fatoority.com/java/reference/api/)

# ComplianceCsid

Source: https://docs.fatoority.com/java/reference/api/ComplianceCsid/

Compliance credentials, used only for ZATCA's onboarding checks.

```java
class ComplianceCsid implements AutoCloseable
```

## Create

### `create`

```java
static ComplianceCsid create(
    Environment environment,
    String requestId,
    String token,
    String secret
)
```

### `decodeResponse`

```java
static ComplianceCsid decodeResponse(
    Environment environment,
    ZatcaHttpResponse response
)
```

Decode the response to a request for compliance credentials, for example one stored before a restart, with `ZatcaHttpResponse.create`.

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
