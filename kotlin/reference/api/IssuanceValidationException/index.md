[All types](https://docs.fatoority.com/kotlin/reference/api/)

# IssuanceValidationException

Source: https://docs.fatoority.com/kotlin/reference/api/IssuanceValidationException/

A signed invoice did not pass `SignedInvoice.validateForIssuance` (code 2).

The report is released with the exception, so you do not have to close it.

## Properties

| Property | Description |
| --- | --- |
| `findings: List<ZatcaFindingData>, /** * The report of the whole run, with the outcome [IssuanceOutcome.Rejected]. Store this one: its * [IssuanceReport.profileReport] alone can be valid, if only the counter or the certificate is wrong. */ val report: IssuanceReport, ) : ValidationException(message, detailsJson) /** Structured input, such as a properties file or an API response body, could not be parsed (code 3). */ open class ParseException @JvmOverloads constructor(message: String, detailsJson: String` | Every finding, errors and warnings: those of the profile report, then those of the checks that it does not cover. |
| `report: IssuanceReport, ) : ValidationException(message, detailsJson) /** Structured input, such as a properties file or an API response body, could not be parsed (code 3). */ open class ParseException @JvmOverloads constructor(message: String, detailsJson: String` | The report of the whole run, with the outcome `IssuanceOutcome.Rejected`. Store this one: its `IssuanceReport.profileReport` alone can be valid, if only the counter or the certificate is wrong. |
