[All types](https://docs.fatoority.com/kotlin/reference/api/)

# IssuanceReport

Source: https://docs.fatoority.com/kotlin/reference/api/IssuanceReport/

Everything one run of the checks before issuance established, whether it passed or not.

This is the record to store. Its outcome is the verdict on the whole run, and its findings include those about the counter and the certificate, which the profile report alone does not have.

```kotlin
class IssuanceReport : AutoCloseable
```

## Properties

| Property | Description |
| --- | --- |
| `outcome: IssuanceOutcome` | The verdict on the whole run. |
| `additionalFindings: List<ZatcaFindingData>` | Findings of the checks that the profile does not have, about the counter and the certificate. The items are copies: they stay valid after `close`, and have nothing to close. |

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.

### `profileReport`

```kotlin
fun profileReport(): ZatcaValidationReport
```

The report of the ZATCA profile alone, with the profile, the evaluation time and the coverage of each stage. It is not the verdict: it can be valid in a rejected run, when only the counter or the certificate is wrong.

### `toJson`

```kotlin
fun toJson(): String
```

The report serialized as JSON: `schema_version`, `outcome`, `profile_report` and `additional_findings`.
