[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraZatcaStageReport

Source: https://docs.fatoority.com/c/reference/api/FatooraZatcaStageReport/

Result of one validation stage.

```c
typedef struct FatooraZatcaStageReport FatooraZatcaStageReport
```

## Methods

### `fatoora_zatca_stage_report_stage`

```c
FatooraStatus fatoora_zatca_stage_report_stage(const FatooraZatcaStageReport *self,
    FatooraZatcaStage *out,
    FatooraError **error);
```

### `fatoora_zatca_stage_report_status`

```c
FatooraStatus fatoora_zatca_stage_report_status(const FatooraZatcaStageReport *self,
    FatooraZatcaStageStatus *out,
    FatooraError **error);
```

### `fatoora_zatca_stage_report_provenance`

```c
FatooraStatus fatoora_zatca_stage_report_provenance(const FatooraZatcaStageReport *self,
    FatooraZatcaRuleSource **out,
    FatooraError **error);
```

Pinned rule source, for the CEN and KSA business-rule stages.

### `fatoora_zatca_stage_report_evaluated_assertions_len`

```c
FatooraStatus fatoora_zatca_stage_report_evaluated_assertions_len(const FatooraZatcaStageReport *self,
    size_t *out,
    FatooraError **error);
```

### `fatoora_zatca_stage_report_evaluated_assertion`

```c
FatooraStatus fatoora_zatca_stage_report_evaluated_assertion(const FatooraZatcaStageReport *self,
    size_t index,
    char **out,
    FatooraError **error);
```

### `fatoora_zatca_stage_report_findings_len`

```c
FatooraStatus fatoora_zatca_stage_report_findings_len(const FatooraZatcaStageReport *self,
    size_t *out,
    FatooraError **error);
```

### `fatoora_zatca_stage_report_finding`

```c
FatooraStatus fatoora_zatca_stage_report_finding(const FatooraZatcaStageReport *self,
    size_t index,
    FatooraZatcaFinding **out,
    FatooraError **error);
```

### `fatoora_zatca_stage_report_free`

```c
void fatoora_zatca_stage_report_free(FatooraZatcaStageReport *self);
```

Free the handle. Accepts `NULL`.
