[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraPaymentMeans

Source: https://docs.fatoority.com/c/reference/api/FatooraPaymentMeans/

A payment method code with optional instructions and account.

```c
typedef struct FatooraPaymentMeans FatooraPaymentMeans
```

## Create

### `fatoora_payment_means_new`

```c
FatooraStatus fatoora_payment_means_new(const char *code,
    const char *instruction,
    FatooraPaymentMeans **out,
    FatooraError **error);
```

## Methods

### `fatoora_payment_means_with_instruction_note`

```c
FatooraStatus fatoora_payment_means_with_instruction_note(const FatooraPaymentMeans *self,
    const char *value,
    FatooraPaymentMeans **out,
    FatooraError **error);
```

### `fatoora_payment_means_instruction_notes_len`

```c
FatooraStatus fatoora_payment_means_instruction_notes_len(const FatooraPaymentMeans *self,
    size_t *out,
    FatooraError **error);
```

Deprecated: use `instructionNotes()`.

### `fatoora_payment_means_instruction_note_at`

```c
FatooraStatus fatoora_payment_means_instruction_note_at(const FatooraPaymentMeans *self,
    size_t index,
    char **out,
    FatooraError **error);
```

Deprecated: use `instructionNotes()`.

### `fatoora_payment_means_with_account`

```c
FatooraStatus fatoora_payment_means_with_account(const FatooraPaymentMeans *self,
    const char *id,
    const char *terms,
    FatooraPaymentMeans **out,
    FatooraError **error);
```

### `fatoora_payment_means_code`

```c
FatooraStatus fatoora_payment_means_code(const FatooraPaymentMeans *self,
    char **out,
    FatooraError **error);
```

### `fatoora_payment_means_instruction_note`

```c
FatooraStatus fatoora_payment_means_instruction_note(const FatooraPaymentMeans *self,
    char **out,
    FatooraError **error);
```

### `fatoora_payment_means_has_account`

```c
FatooraStatus fatoora_payment_means_has_account(const FatooraPaymentMeans *self,
    bool *out,
    FatooraError **error);
```

### `fatoora_payment_means_account_identifier`

```c
FatooraStatus fatoora_payment_means_account_identifier(const FatooraPaymentMeans *self,
    char **out,
    FatooraError **error);
```

### `fatoora_payment_means_payment_terms`

```c
FatooraStatus fatoora_payment_means_payment_terms(const FatooraPaymentMeans *self,
    char **out,
    FatooraError **error);
```

### `fatoora_payment_means_free`

```c
void fatoora_payment_means_free(FatooraPaymentMeans *self);
```

Free the handle. Accepts `NULL`.
