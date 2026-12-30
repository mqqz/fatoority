[All types](https://docs.fatoority.com/java/reference/api/)

# IssuanceValidationException

Source: https://docs.fatoority.com/java/reference/api/IssuanceValidationException/

A signed invoice did not pass `SignedInvoice.validateForIssuance` (code 2).

The report is released with the exception, so you do not have to close it.

## Methods

### `getFindings`

```java
List<ZatcaFindingData> getFindings()
```

Every finding, errors and warnings: those of the profile report, then those of the checks that it does not cover.

### `getReport`

```java
IssuanceReport getReport()
```

The report of the whole run, with the outcome `IssuanceOutcome.Rejected`. Store this one: its `IssuanceReport.profileReport` alone can be valid, if only the counter or the certificate is wrong.
