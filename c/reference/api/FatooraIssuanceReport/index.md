[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraIssuanceReport

Source: https://docs.fatoority.com/c/reference/api/FatooraIssuanceReport/

Opaque handle.

```c
typedef struct FatooraIssuanceReport FatooraIssuanceReport
```

## Methods

### `fatoora_issuance_report_outcome`

```c
FatooraStatus fatoora_issuance_report_outcome(const FatooraIssuanceReport *self,
    FatooraIssuanceOutcome *out,
    FatooraError **error);
```

The verdict on the whole run.

### `fatoora_issuance_report_profile_report`

```c
FatooraStatus fatoora_issuance_report_profile_report(const FatooraIssuanceReport *self,
    FatooraZatcaValidationReport **out,
    FatooraError **error);
```

The report of the ZATCA profile alone, as from `Xml.validateZatca`. It is not the verdict: it can be valid in a rejected run, when only the counter or the certificate is wrong.

### `fatoora_issuance_report_additional_findings_len`

```c
FatooraStatus fatoora_issuance_report_additional_findings_len(const FatooraIssuanceReport *self,
    size_t *out,
    FatooraError **error);
```

### `fatoora_issuance_report_additional_finding`

```c
FatooraStatus fatoora_issuance_report_additional_finding(const FatooraIssuanceReport *self,
    size_t index,
    FatooraZatcaFinding **out,
    FatooraError **error);
```

### `fatoora_issuance_report_to_json`

```c
FatooraStatus fatoora_issuance_report_to_json(const FatooraIssuanceReport *self,
    char **out,
    FatooraError **error);
```

### `fatoora_issuance_report_free`

```c
void fatoora_issuance_report_free(FatooraIssuanceReport *self);
```

Free the handle. Accepts `NULL`.
