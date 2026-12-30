[All types](https://docs.fatoority.com/csharp/reference/api/)

# RenewalOutcome

Source: https://docs.fatoority.com/csharp/reference/api/RenewalOutcome/

What ZATCA returned for a renewal: `ComplianceRequired` or `Renewed`. Keep the current production credentials until you have the new ones.

You own the credentials in either case, so dispose them when you are done.

```csharp
public abstract record RenewalOutcome
```

## Create

### `DecodeResponse`

```csharp
static RenewalOutcome DecodeResponse(
    ZatcaEnvironment environment,
    ZatcaHttpResponse response
)
```

Decode the response to a renewal, for example one stored before a restart, with `ZatcaHttpResponse.Create`. The result is the same as from the client or the prepared request.

Throws `NetworkException` when the body has the credentials, and it is not complete.

Throws `FatooraException` when the response has no usable credentials.

## Types

### `ComplianceRequired`

```csharp
sealed record ComplianceRequired(ComplianceCsid Credentials) : RenewalOutcome
```

The new certificate must pass the compliance checks first. Send sample invoices with these credentials, then exchange them through `ZatcaClient.RequestProductionCsid`. They cannot report or clear invoices.

### `Renewed`

```csharp
sealed record Renewed(ProductionCsid Credentials) : RenewalOutcome
```

The renewal is complete: these are the new production credentials.
