[All types](https://docs.fatoority.com/java/reference/api/)

# ZatcaStageReportData

Source: https://docs.fatoority.com/java/reference/api/ZatcaStageReportData/

Coverage and findings from one validation stage.

Plain data copied from `ZatcaStageReport`, with nothing to close.

## Methods

### `getStage`

```java
ZatcaStage getStage()
```

Which stage this is.

### `getStatus`

```java
ZatcaStageStatus getStatus()
```

Whether the stage ran to completion.

### `getProvenance`

```java
ZatcaRuleSourceData getProvenance()
```

Pinned rule source, for the CEN and KSA business-rule stages.

### `getEvaluatedAssertions`

```java
List<String> getEvaluatedAssertions()
```

Rules whose selected contexts were all evaluated.

### `getFindings`

```java
List<ZatcaFindingData> getFindings()
```

The problems found.
