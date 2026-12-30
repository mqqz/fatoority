[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraZatcaFinding

Source: https://docs.fatoority.com/c/reference/api/FatooraZatcaFinding/

One rule finding.

```c
typedef struct FatooraZatcaFinding FatooraZatcaFinding
```

## Methods

### `fatoora_zatca_finding_assertion_site`

```c
FatooraStatus fatoora_zatca_finding_assertion_site(const FatooraZatcaFinding *self,
    char **out,
    FatooraError **error);
```

Rule assertion that produced the finding, for business-rule findings.

### `fatoora_zatca_finding_layer`

```c
FatooraStatus fatoora_zatca_finding_layer(const FatooraZatcaFinding *self,
    FatooraValidationLayer *out,
    FatooraError **error);
```

### `fatoora_zatca_finding_code`

```c
FatooraStatus fatoora_zatca_finding_code(const FatooraZatcaFinding *self,
    char **out,
    FatooraError **error);
```

Library-owned rule identifier, independent of message wording.

### `fatoora_zatca_finding_severity`

```c
FatooraStatus fatoora_zatca_finding_severity(const FatooraZatcaFinding *self,
    FatooraSeverity *out,
    FatooraError **error);
```

### `fatoora_zatca_finding_message`

```c
FatooraStatus fatoora_zatca_finding_message(const FatooraZatcaFinding *self,
    char **out,
    FatooraError **error);
```

Human-readable text; the wording is not a stable API.

### `fatoora_zatca_finding_location_kind`

```c
FatooraStatus fatoora_zatca_finding_location_kind(const FatooraZatcaFinding *self,
    FatooraValidationLocationKind *out,
    bool *has_value,
    FatooraError **error);
```

### `fatoora_zatca_finding_location_path`

```c
FatooraStatus fatoora_zatca_finding_location_path(const FatooraZatcaFinding *self,
    char **out,
    FatooraError **error);
```

### `fatoora_zatca_finding_location_line`

```c
FatooraStatus fatoora_zatca_finding_location_line(const FatooraZatcaFinding *self,
    uint32_t *out,
    bool *has_value,
    FatooraError **error);
```

### `fatoora_zatca_finding_location_column`

```c
FatooraStatus fatoora_zatca_finding_location_column(const FatooraZatcaFinding *self,
    uint32_t *out,
    bool *has_value,
    FatooraError **error);
```

### `fatoora_zatca_finding_free`

```c
void fatoora_zatca_finding_free(FatooraZatcaFinding *self);
```

Free the handle. Accepts `NULL`.
