[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraError

Source: https://docs.fatoority.com/c/reference/api/FatooraError/

Details of a failed operation.

```c
typedef struct FatooraError FatooraError
```

## Methods

### `fatoora_error_free`

```c
void fatoora_error_free(FatooraError *error);
```

Free the handle. Accepts `NULL`.

### `fatoora_error_code`

```c
FatooraStatus fatoora_error_code(const FatooraError *error);
```

### `fatoora_error_message`

```c
const char *fatoora_error_message(const FatooraError *error);
```

### `fatoora_error_details_json`

```c
const char *fatoora_error_details_json(const FatooraError *error);
```
