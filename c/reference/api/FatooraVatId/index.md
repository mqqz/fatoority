[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraVatId

Source: https://docs.fatoority.com/c/reference/api/FatooraVatId/

A VAT registration number.

```c
typedef struct FatooraVatId FatooraVatId
```

## Methods

### `fatoora_vat_id_value`

```c
FatooraStatus fatoora_vat_id_value(const FatooraVatId *self,
    char **out,
    FatooraError **error);
```

### `fatoora_vat_id_free`

```c
void fatoora_vat_id_free(FatooraVatId *self);
```

Free the handle. Accepts `NULL`.
