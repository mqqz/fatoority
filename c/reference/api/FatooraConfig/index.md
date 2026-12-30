[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraConfig

Source: https://docs.fatoority.com/c/reference/api/FatooraConfig/

Selects the ZATCA environment.

```c
typedef struct FatooraConfig FatooraConfig
```

## Create

### `fatoora_config_new`

```c
FatooraStatus fatoora_config_new(FatooraEnvironment env,
    FatooraConfig **out,
    FatooraError **error);
```

## Methods

### `fatoora_config_env`

```c
FatooraStatus fatoora_config_env(const FatooraConfig *self,
    FatooraEnvironment *out,
    FatooraError **error);
```

### `fatoora_config_free`

```c
void fatoora_config_free(FatooraConfig *self);
```

Free the handle. Accepts `NULL`.
