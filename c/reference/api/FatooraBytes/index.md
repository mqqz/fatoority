[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraBytes

Source: https://docs.fatoority.com/c/reference/api/FatooraBytes/

Binary output owned by the library.

```c
typedef struct FatooraBytes FatooraBytes
```

## Methods

### `fatoora_bytes_as_slice`

```c
FatooraStatus fatoora_bytes_as_slice(const FatooraBytes *self,
    FatooraBytesView *out,
    FatooraError **error);
```

### `fatoora_bytes_free`

```c
void fatoora_bytes_free(FatooraBytes *self);
```

Free the handle. Accepts `NULL`.
