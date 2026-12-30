[All types](https://docs.fatoority.com/kotlin/reference/api/)

# ZatcaValidationReport

Source: https://docs.fatoority.com/kotlin/reference/api/ZatcaValidationReport/

Owned results of local ZATCA validation with explicit stage coverage.

Completion and validity describe only the local profile; they do not establish acceptance by ZATCA or certificate issuer trust.

```kotlin
class ZatcaValidationReport : AutoCloseable
```

## Properties

| Property | Description |
| --- | --- |
| `schemaVersion: Long` | Version of the report's serialized format. |
| `profile: String` | Identifier of the validation profile (the ZATCA SDK release it mirrors). |
| `evaluatedAt: String` | RFC 3339 instant used for time-dependent rules. |
| `isComplete: Boolean` | Whether every required stage finished exactly once. |
| `hasErrors: Boolean` | Whether any stage, including an incomplete stage, reported an error. |
| `isValid: Boolean` | Whether validation is complete and contains no error findings. |
| `stages: List<ZatcaStageReportData>` | The report of each stage, in order. The items are copies: they stay valid after `close`, and have nothing to close. |
| `stagesLen: BigInteger` | Deprecated: use `stages`. |

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.

### `stage`

```kotlin
fun stage(index: BigInteger): ZatcaStageReport
```

Deprecated: use `stages`.

### `toJson`

```kotlin
fun toJson(): String
```

The report serialized as JSON, including the derived `is_complete`, `has_errors` and `is_valid` fields.
