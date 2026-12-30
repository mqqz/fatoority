[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraZatcaValidationReport

Source: https://docs.fatoority.com/c/reference/api/FatooraZatcaValidationReport/

Result of the local ZATCA checks.

```c
typedef struct FatooraZatcaValidationReport FatooraZatcaValidationReport
```

## Methods

### `fatoora_zatca_validation_report_schema_version`

```c
FatooraStatus fatoora_zatca_validation_report_schema_version(const FatooraZatcaValidationReport *self,
    uint32_t *out,
    FatooraError **error);
```

Version of the report's serialized format.

### `fatoora_zatca_validation_report_profile`

```c
FatooraStatus fatoora_zatca_validation_report_profile(const FatooraZatcaValidationReport *self,
    char **out,
    FatooraError **error);
```

Identifier of the validation profile (the ZATCA SDK release it mirrors).

### `fatoora_zatca_validation_report_evaluated_at`

```c
FatooraStatus fatoora_zatca_validation_report_evaluated_at(const FatooraZatcaValidationReport *self,
    char **out,
    FatooraError **error);
```

RFC 3339 instant used for time-dependent rules.

### `fatoora_zatca_validation_report_is_complete`

```c
FatooraStatus fatoora_zatca_validation_report_is_complete(const FatooraZatcaValidationReport *self,
    bool *out,
    FatooraError **error);
```

Whether every required stage finished exactly once.

### `fatoora_zatca_validation_report_has_errors`

```c
FatooraStatus fatoora_zatca_validation_report_has_errors(const FatooraZatcaValidationReport *self,
    bool *out,
    FatooraError **error);
```

Whether any stage, including an incomplete stage, reported an error.

### `fatoora_zatca_validation_report_is_valid`

```c
FatooraStatus fatoora_zatca_validation_report_is_valid(const FatooraZatcaValidationReport *self,
    bool *out,
    FatooraError **error);
```

Whether validation is complete and contains no error findings.

### `fatoora_zatca_validation_report_stages_len`

```c
FatooraStatus fatoora_zatca_validation_report_stages_len(const FatooraZatcaValidationReport *self,
    size_t *out,
    FatooraError **error);
```

### `fatoora_zatca_validation_report_stage`

```c
FatooraStatus fatoora_zatca_validation_report_stage(const FatooraZatcaValidationReport *self,
    size_t index,
    FatooraZatcaStageReport **out,
    FatooraError **error);
```

### `fatoora_zatca_validation_report_to_json`

```c
FatooraStatus fatoora_zatca_validation_report_to_json(const FatooraZatcaValidationReport *self,
    char **out,
    FatooraError **error);
```

### `fatoora_zatca_validation_report_free`

```c
void fatoora_zatca_validation_report_free(FatooraZatcaValidationReport *self);
```

Free the handle. Accepts `NULL`.
