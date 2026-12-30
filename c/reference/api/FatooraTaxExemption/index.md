[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraTaxExemption

Source: https://docs.fatoority.com/c/reference/api/FatooraTaxExemption/

Why a line or VAT group is exempt or zero-rated.

```c
typedef struct FatooraTaxExemption FatooraTaxExemption
```

## Create

### `fatoora_tax_exemption_new`

```c
FatooraStatus fatoora_tax_exemption_new(const char *code,
    const char *reason,
    FatooraTaxExemption **out,
    FatooraError **error);
```

## Methods

### `fatoora_tax_exemption_reason_code`

```c
FatooraStatus fatoora_tax_exemption_reason_code(const FatooraTaxExemption *self,
    char **out,
    FatooraError **error);
```

### `fatoora_tax_exemption_reason`

```c
FatooraStatus fatoora_tax_exemption_reason(const FatooraTaxExemption *self,
    char **out,
    FatooraError **error);
```

### `fatoora_tax_exemption_free`

```c
void fatoora_tax_exemption_free(FatooraTaxExemption *self);
```

Free the handle. Accepts `NULL`.
