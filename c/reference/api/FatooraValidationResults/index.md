[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraValidationResults

Source: https://docs.fatoority.com/c/reference/api/FatooraValidationResults/

The messages in a ZATCA response.

```c
typedef struct FatooraValidationResults FatooraValidationResults
```

## Methods

### `fatoora_validation_results_status`

```c
FatooraStatus fatoora_validation_results_status(const FatooraValidationResults *self,
    FatooraValidationStatus *out,
    bool *has_value,
    FatooraError **error);
```

The parsed overall status, or null when the response has none.

### `fatoora_validation_results_status_raw`

```c
FatooraStatus fatoora_validation_results_status_raw(const FatooraValidationResults *self,
    char **out,
    FatooraError **error);
```

The overall status exactly as ZATCA sent it, or null when absent.

### `fatoora_validation_results_info_len`

```c
FatooraStatus fatoora_validation_results_info_len(const FatooraValidationResults *self,
    size_t *out,
    FatooraError **error);
```

Deprecated: use `infos()`.

### `fatoora_validation_results_info_message`

```c
FatooraStatus fatoora_validation_results_info_message(const FatooraValidationResults *self,
    size_t index,
    FatooraValidationMessage **out,
    FatooraError **error);
```

Deprecated: use `infos()`.

### `fatoora_validation_results_warning_len`

```c
FatooraStatus fatoora_validation_results_warning_len(const FatooraValidationResults *self,
    size_t *out,
    FatooraError **error);
```

Deprecated: use `warnings()`.

### `fatoora_validation_results_warning_message`

```c
FatooraStatus fatoora_validation_results_warning_message(const FatooraValidationResults *self,
    size_t index,
    FatooraValidationMessage **out,
    FatooraError **error);
```

Deprecated: use `warnings()`.

### `fatoora_validation_results_error_len`

```c
FatooraStatus fatoora_validation_results_error_len(const FatooraValidationResults *self,
    size_t *out,
    FatooraError **error);
```

Deprecated: use `errors()`.

### `fatoora_validation_results_error_message`

```c
FatooraStatus fatoora_validation_results_error_message(const FatooraValidationResults *self,
    size_t index,
    FatooraValidationMessage **out,
    FatooraError **error);
```

Deprecated: use `errors()`.

### `fatoora_validation_results_free`

```c
void fatoora_validation_results_free(FatooraValidationResults *self);
```

Free the handle. Accepts `NULL`.
