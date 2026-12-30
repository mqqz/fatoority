[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraBytesList

Source: https://docs.fatoority.com/c/reference/api/FatooraBytesList/

A list of binary values.

```c
typedef struct FatooraBytesList FatooraBytesList
```

## Methods

### `fatoora_bytes_list_len`

```c
FatooraStatus fatoora_bytes_list_len(const FatooraBytesList *self,
    size_t *out,
    FatooraError **error);
```

Deprecated: use `toArray()`.

### `fatoora_bytes_list_is_empty`

```c
FatooraStatus fatoora_bytes_list_is_empty(const FatooraBytesList *self,
    bool *out,
    FatooraError **error);
```

### `fatoora_bytes_list_get`

```c
FatooraStatus fatoora_bytes_list_get(const FatooraBytesList *self,
    size_t index,
    FatooraBytes **out,
    FatooraError **error);
```

Deprecated: use `toArray()`.

### `fatoora_bytes_list_free`

```c
void fatoora_bytes_list_free(FatooraBytesList *self);
```

Free the handle. Accepts `NULL`.
