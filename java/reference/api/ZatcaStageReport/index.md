[All types](https://docs.fatoority.com/java/reference/api/)

# ZatcaStageReport

Source: https://docs.fatoority.com/java/reference/api/ZatcaStageReport/

Coverage and findings from one validation stage.

```java
class ZatcaStageReport implements AutoCloseable
```

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `getStage`

```java
ZatcaStage getStage()
```

### `getStatus`

```java
ZatcaStageStatus getStatus()
```

### `getEvaluatedAssertions`

```java
List<String> getEvaluatedAssertions()
```

Rules whose selected contexts were all evaluated.

The items are copies: they stay valid after `close`, and have nothing to close.

### `getEvaluatedAssertionsLen`

```java
BigInteger getEvaluatedAssertionsLen()
```

Deprecated: use `getEvaluatedAssertions()`.

### `getFindings`

```java
List<ZatcaFindingData> getFindings()
```

The problems found.

The items are copies: they stay valid after `close`, and have nothing to close.

### `getFindingsLen`

```java
BigInteger getFindingsLen()
```

Deprecated: use `getFindings()`.

### `provenance`

```java
ZatcaRuleSource provenance()
```

Pinned rule source, for the CEN and KSA business-rule stages.

### `evaluatedAssertion`

```java
String evaluatedAssertion(BigInteger index)
```

Deprecated: use `getEvaluatedAssertions()`.

### `finding`

```java
ZatcaFinding finding(BigInteger index)
```

Deprecated: use `getFindings()`.
