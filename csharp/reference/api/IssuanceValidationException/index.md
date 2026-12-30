[All types](https://docs.fatoority.com/csharp/reference/api/)

# IssuanceValidationException

Source: https://docs.fatoority.com/csharp/reference/api/IssuanceValidationException/

A signed invoice did not pass `SignedInvoice.ValidateForIssuance` (code 2).

The finalizer releases the report, so you do not have to dispose it.

```csharp
public class IssuanceValidationException : ValidationException
```

## Properties

| Property | Description |
| --- | --- |
| `IReadOnlyList<ZatcaFindingData> Findings { get; }` | Every finding, errors and warnings: those of the profile report, then those of the checks that it does not cover. |
| `IssuanceReport Report { get; }` | The report of the whole run, with the outcome `IssuanceOutcome.Rejected`. Store this one: its `IssuanceReport.ProfileReport` alone can be valid, if only the counter or the certificate is wrong. |
