[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraAddress

Source: https://docs.fatoority.com/c/reference/api/FatooraAddress/

A postal address.

```c
typedef struct FatooraAddress FatooraAddress
```

## Create

### `fatoora_address_new`

```c
FatooraStatus fatoora_address_new(const FatooraAddressOptions *options,
    FatooraAddress **out,
    FatooraError **error);
```

## Methods

### `fatoora_address_with_province`

```c
FatooraStatus fatoora_address_with_province(const FatooraAddress *self,
    const char *value,
    FatooraAddress **out,
    FatooraError **error);
```

### `fatoora_address_province`

```c
FatooraStatus fatoora_address_province(const FatooraAddress *self,
    char **out,
    FatooraError **error);
```

### `fatoora_address_city`

```c
FatooraStatus fatoora_address_city(const FatooraAddress *self,
    char **out,
    FatooraError **error);
```

### `fatoora_address_street`

```c
FatooraStatus fatoora_address_street(const FatooraAddress *self,
    char **out,
    FatooraError **error);
```

### `fatoora_address_building_number`

```c
FatooraStatus fatoora_address_building_number(const FatooraAddress *self,
    char **out,
    FatooraError **error);
```

### `fatoora_address_postal_code`

```c
FatooraStatus fatoora_address_postal_code(const FatooraAddress *self,
    char **out,
    FatooraError **error);
```

### `fatoora_address_country_code`

```c
FatooraStatus fatoora_address_country_code(const FatooraAddress *self,
    char **out,
    FatooraError **error);
```

### `fatoora_address_additional_street`

```c
FatooraStatus fatoora_address_additional_street(const FatooraAddress *self,
    char **out,
    FatooraError **error);
```

### `fatoora_address_additional_number`

```c
FatooraStatus fatoora_address_additional_number(const FatooraAddress *self,
    char **out,
    FatooraError **error);
```

### `fatoora_address_district`

```c
FatooraStatus fatoora_address_district(const FatooraAddress *self,
    char **out,
    FatooraError **error);
```

### `fatoora_address_free`

```c
void fatoora_address_free(FatooraAddress *self);
```

Free the handle. Accepts `NULL`.
