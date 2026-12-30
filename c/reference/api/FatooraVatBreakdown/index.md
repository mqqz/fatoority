[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraVatBreakdown

Source: https://docs.fatoority.com/c/reference/api/FatooraVatBreakdown/

Taxable amount and VAT for one category and rate.

```c
typedef struct FatooraVatBreakdown FatooraVatBreakdown
```

## Create

### `fatoora_vat_breakdown_new`

```c
FatooraStatus fatoora_vat_breakdown_new(FatooraVatCategory category,
    const char *rate,
    const char *taxable_amount,
    const char *tax_amount,
    const FatooraTaxExemption *exemption,
    FatooraVatBreakdown **out,
    FatooraError **error);
```

## Methods

### `fatoora_vat_breakdown_has_vat_rate`

```c
FatooraStatus fatoora_vat_breakdown_has_vat_rate(const FatooraVatBreakdown *self,
    bool *out,
    FatooraError **error);
```

### `fatoora_vat_breakdown_omit_vat_rate`

```c
FatooraStatus fatoora_vat_breakdown_omit_vat_rate(const FatooraVatBreakdown *self,
    FatooraVatBreakdown **out,
    FatooraError **error);
```

### `fatoora_vat_breakdown_category`

```c
FatooraStatus fatoora_vat_breakdown_category(const FatooraVatBreakdown *self,
    FatooraVatCategory *out,
    FatooraError **error);
```

### `fatoora_vat_breakdown_rate`

```c
FatooraStatus fatoora_vat_breakdown_rate(const FatooraVatBreakdown *self,
    char **out,
    FatooraError **error);
```

### `fatoora_vat_breakdown_taxable_amount`

```c
FatooraStatus fatoora_vat_breakdown_taxable_amount(const FatooraVatBreakdown *self,
    char **out,
    FatooraError **error);
```

### `fatoora_vat_breakdown_tax_amount`

```c
FatooraStatus fatoora_vat_breakdown_tax_amount(const FatooraVatBreakdown *self,
    char **out,
    FatooraError **error);
```

### `fatoora_vat_breakdown_exemption`

```c
FatooraStatus fatoora_vat_breakdown_exemption(const FatooraVatBreakdown *self,
    FatooraTaxExemption **out,
    FatooraError **error);
```

### `fatoora_vat_breakdown_free`

```c
void fatoora_vat_breakdown_free(FatooraVatBreakdown *self);
```

Free the handle. Accepts `NULL`.
