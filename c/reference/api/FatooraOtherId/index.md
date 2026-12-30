[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraOtherId

Source: https://docs.fatoority.com/c/reference/api/FatooraOtherId/

An identifier and its scheme, such as a commercial registration number.

```c
typedef struct FatooraOtherId FatooraOtherId
```

## Methods

### `fatoora_other_id_value`

```c
FatooraStatus fatoora_other_id_value(const FatooraOtherId *self,
    char **out,
    FatooraError **error);
```

### `fatoora_other_id_scheme`

```c
FatooraStatus fatoora_other_id_scheme(const FatooraOtherId *self,
    char **out,
    FatooraError **error);
```

### `fatoora_other_id_free`

```c
void fatoora_other_id_free(FatooraOtherId *self);
```

Free the handle. Accepts `NULL`.
