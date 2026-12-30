[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraParty

Source: https://docs.fatoority.com/c/reference/api/FatooraParty/

A seller or buyer.

```c
typedef struct FatooraParty FatooraParty
```

## Methods

### `fatoora_party_identifiers_len`

```c
FatooraStatus fatoora_party_identifiers_len(const FatooraParty *self,
    size_t *out,
    FatooraError **error);
```

Deprecated: use `identifiers()`.

### `fatoora_party_identifier`

```c
FatooraStatus fatoora_party_identifier(const FatooraParty *self,
    size_t index,
    FatooraOtherId **out,
    FatooraError **error);
```

Deprecated: use `identifiers()`.

### `fatoora_party_address`

```c
FatooraStatus fatoora_party_address(const FatooraParty *self,
    FatooraAddress **out,
    FatooraError **error);
```

### `fatoora_party_vat_id`

```c
FatooraStatus fatoora_party_vat_id(const FatooraParty *self,
    FatooraVatId **out,
    FatooraError **error);
```

### `fatoora_party_other_id`

```c
FatooraStatus fatoora_party_other_id(const FatooraParty *self,
    FatooraOtherId **out,
    FatooraError **error);
```

### `fatoora_party_name`

```c
FatooraStatus fatoora_party_name(const FatooraParty *self,
    char **out,
    FatooraError **error);
```

### `fatoora_party_free`

```c
void fatoora_party_free(FatooraParty *self);
```

Free the handle. Accepts `NULL`.
