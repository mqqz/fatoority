[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraAllowanceCharge

Source: https://docs.fatoority.com/c/reference/api/FatooraAllowanceCharge/

A document-level discount or surcharge with its VAT category and rate.

```c
typedef struct FatooraAllowanceCharge FatooraAllowanceCharge
```

## Create

### `fatoora_allowance_charge_new`

```c
FatooraStatus fatoora_allowance_charge_new(FatooraAdjustmentKind kind,
    const char *amount,
    const char *reason,
    const char *reason_code,
    FatooraVatCategory category,
    const char *rate,
    const FatooraTaxExemption *exemption,
    FatooraAllowanceCharge **out,
    FatooraError **error);
```

## Methods

### `fatoora_allowance_charge_has_vat_rate`

```c
FatooraStatus fatoora_allowance_charge_has_vat_rate(const FatooraAllowanceCharge *self,
    bool *out,
    FatooraError **error);
```

### `fatoora_allowance_charge_omit_vat_rate`

```c
FatooraStatus fatoora_allowance_charge_omit_vat_rate(const FatooraAllowanceCharge *self,
    FatooraAllowanceCharge **out,
    FatooraError **error);
```

### `fatoora_allowance_charge_with_percentage`

```c
FatooraStatus fatoora_allowance_charge_with_percentage(const FatooraAllowanceCharge *self,
    const char *base,
    const char *percent,
    FatooraAllowanceCharge **out,
    FatooraError **error);
```

Retain this adjustment's metadata and check its percentage calculation.

### `fatoora_allowance_charge_base_amount`

```c
FatooraStatus fatoora_allowance_charge_base_amount(const FatooraAllowanceCharge *self,
    char **out,
    FatooraError **error);
```

### `fatoora_allowance_charge_percentage`

```c
FatooraStatus fatoora_allowance_charge_percentage(const FatooraAllowanceCharge *self,
    char **out,
    FatooraError **error);
```

### `fatoora_allowance_charge_kind`

```c
FatooraStatus fatoora_allowance_charge_kind(const FatooraAllowanceCharge *self,
    FatooraAdjustmentKind *out,
    FatooraError **error);
```

### `fatoora_allowance_charge_amount`

```c
FatooraStatus fatoora_allowance_charge_amount(const FatooraAllowanceCharge *self,
    char **out,
    FatooraError **error);
```

### `fatoora_allowance_charge_rate`

```c
FatooraStatus fatoora_allowance_charge_rate(const FatooraAllowanceCharge *self,
    char **out,
    FatooraError **error);
```

### `fatoora_allowance_charge_category`

```c
FatooraStatus fatoora_allowance_charge_category(const FatooraAllowanceCharge *self,
    FatooraVatCategory *out,
    FatooraError **error);
```

### `fatoora_allowance_charge_with_tax_category_count`

```c
FatooraStatus fatoora_allowance_charge_with_tax_category_count(const FatooraAllowanceCharge *self,
    size_t count,
    FatooraAllowanceCharge **out,
    FatooraError **error);
```

Return an independent adjustment with the given number of identical tax classifications.

### `fatoora_allowance_charge_tax_category_count`

```c
FatooraStatus fatoora_allowance_charge_tax_category_count(const FatooraAllowanceCharge *self,
    size_t *out,
    FatooraError **error);
```

### `fatoora_allowance_charge_reason`

```c
FatooraStatus fatoora_allowance_charge_reason(const FatooraAllowanceCharge *self,
    char **out,
    FatooraError **error);
```

### `fatoora_allowance_charge_reason_code`

```c
FatooraStatus fatoora_allowance_charge_reason_code(const FatooraAllowanceCharge *self,
    char **out,
    FatooraError **error);
```

### `fatoora_allowance_charge_exemption`

```c
FatooraStatus fatoora_allowance_charge_exemption(const FatooraAllowanceCharge *self,
    FatooraTaxExemption **out,
    FatooraError **error);
```

### `fatoora_allowance_charge_free`

```c
void fatoora_allowance_charge_free(FatooraAllowanceCharge *self);
```

Free the handle. Accepts `NULL`.
