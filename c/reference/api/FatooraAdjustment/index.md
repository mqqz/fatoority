[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraAdjustment

Source: https://docs.fatoority.com/c/reference/api/FatooraAdjustment/

A discount or surcharge, as an amount or a percentage of a base.

```c
typedef struct FatooraAdjustment FatooraAdjustment
```

## Create

### `fatoora_adjustment_amount`

```c
FatooraStatus fatoora_adjustment_amount(const char *value,
    FatooraAdjustment **out,
    FatooraError **error);
```

### `fatoora_adjustment_percent_of`

```c
FatooraStatus fatoora_adjustment_percent_of(const char *base,
    const char *percent,
    FatooraAdjustment **out,
    FatooraError **error);
```

Create an adjustment of `percent` percent of `base`.

## Methods

### `fatoora_adjustment_supplied_amount`

```c
FatooraStatus fatoora_adjustment_supplied_amount(const FatooraAdjustment *self,
    const char *value,
    FatooraAdjustment **out,
    FatooraError **error);
```

Return a copy with an explicit amount, checked against the percentage calculation.

### `fatoora_adjustment_with_reason`

```c
FatooraStatus fatoora_adjustment_with_reason(const FatooraAdjustment *self,
    const char *reason,
    const char *code,
    FatooraAdjustment **out,
    FatooraError **error);
```

### `fatoora_adjustment_value`

```c
FatooraStatus fatoora_adjustment_value(const FatooraAdjustment *self,
    char **out,
    FatooraError **error);
```

### `fatoora_adjustment_base_amount`

```c
FatooraStatus fatoora_adjustment_base_amount(const FatooraAdjustment *self,
    char **out,
    FatooraError **error);
```

### `fatoora_adjustment_percentage`

```c
FatooraStatus fatoora_adjustment_percentage(const FatooraAdjustment *self,
    char **out,
    FatooraError **error);
```

### `fatoora_adjustment_reason`

```c
FatooraStatus fatoora_adjustment_reason(const FatooraAdjustment *self,
    char **out,
    FatooraError **error);
```

### `fatoora_adjustment_reason_code`

```c
FatooraStatus fatoora_adjustment_reason_code(const FatooraAdjustment *self,
    char **out,
    FatooraError **error);
```

### `fatoora_adjustment_free`

```c
void fatoora_adjustment_free(FatooraAdjustment *self);
```

Free the handle. Accepts `NULL`.
