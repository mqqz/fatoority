[All types](https://docs.fatoority.com/kotlin/reference/api/)

# ZatcaStageReport

Source: https://docs.fatoority.com/kotlin/reference/api/ZatcaStageReport/

Coverage and findings from one validation stage.

```kotlin
class ZatcaStageReport : AutoCloseable
```

## Properties

| Property | Description |
| --- | --- |
| `stage: ZatcaStage` |  |
| `status: ZatcaStageStatus` |  |
| `evaluatedAssertions: List<String>` | Rules whose selected contexts were all evaluated. The items are copies: they stay valid after `close`, and have nothing to close. |
| `evaluatedAssertionsLen: BigInteger` | Deprecated: use `evaluatedAssertions`. |
| `findings: List<ZatcaFindingData>` | The problems found. The items are copies: they stay valid after `close`, and have nothing to close. |
| `findingsLen: BigInteger` | Deprecated: use `findings`. |

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.

### `provenance`

```kotlin
fun provenance(): ZatcaRuleSource?
```

Pinned rule source, for the CEN and KSA business-rule stages.

### `evaluatedAssertion`

```kotlin
fun evaluatedAssertion(index: BigInteger): String
```

Deprecated: use `evaluatedAssertions`.

### `finding`

```kotlin
fun finding(index: BigInteger): ZatcaFinding
```

Deprecated: use `findings`.
