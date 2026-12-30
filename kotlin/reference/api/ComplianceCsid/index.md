[All types](https://docs.fatoority.com/kotlin/reference/api/)

# ComplianceCsid

Source: https://docs.fatoority.com/kotlin/reference/api/ComplianceCsid/

Compliance credentials, used only for ZATCA's onboarding checks.

```kotlin
class ComplianceCsid : AutoCloseable
```

## Create

### `create`

```kotlin
fun create(
    environment: Environment,
    requestId: String?,
    token: String,
    secret: String
): ComplianceCsid
```

### `decodeResponse`

```kotlin
fun decodeResponse(
    environment: Environment,
    response: ZatcaHttpResponse
): ComplianceCsid
```

Decode the response to a request for compliance credentials, for example one stored before a restart, with `ZatcaHttpResponse.create`.

The result is the same as from the client or the prepared request. `environment` is the one the request went to: the response does not say it. The body has the token and secret, so protect it like the credentials.

Throws `NetworkException` if the body has the credentials and is not complete.

## Properties

| Property |
| --- |
| `env: Environment` |
| `requestId: String?` |
| `binarySecurityToken: String` |
| `secret: String` |

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.

### `certificate`

```kotlin
fun certificate(): Certificate
```

The certificate in the binary security token, to sign invoices with or to check its expiry.
