[All types](https://docs.fatoority.com/java/reference/api/)

# RenewalOutcome

Source: https://docs.fatoority.com/java/reference/api/RenewalOutcome/

What ZATCA returned for a renewal. Keep the current production credentials until you have the new ones.

You own the credentials in either case, so close them when you are done.

## Create

### `decodeResponse`

```java
static RenewalOutcome decodeResponse(
    Environment environment,
    ZatcaHttpResponse response
)
```

Decode the response to a renewal, for example one stored before a restart, with `ZatcaHttpResponse.create`.

The result is the same as from the client or the prepared request. `environment` is the one the request went to: the response does not say it. The body has the token and secret, so protect it like the credentials.

Throws `NetworkException` if the body has the credentials and is not complete.

## Types

### `ComplianceRequired`

```java
class RenewalOutcome.ComplianceRequired extends RenewalOutcome
ComplianceCsid getCredentials()
```

The new certificate must pass the compliance checks first. Send sample invoices with `credentials`, then exchange them through `ZatcaClient.requestProductionCsid`. They cannot report or clear invoices.

### `Renewed`

```java
class RenewalOutcome.Renewed extends RenewalOutcome
ProductionCsid getCredentials()
```

The renewal is complete: `credentials` are the new production credentials.
