[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraZatcaRuleSource

Source: https://docs.fatoority.com/c/reference/api/FatooraZatcaRuleSource/

Identifies the pinned rule file a stage used.

```c
typedef struct FatooraZatcaRuleSource FatooraZatcaRuleSource
```

## Methods

### `fatoora_zatca_rule_source_stylesheet`

```c
FatooraStatus fatoora_zatca_rule_source_stylesheet(const FatooraZatcaRuleSource *self,
    char **out,
    FatooraError **error);
```

File name of the upstream rule stylesheet.

### `fatoora_zatca_rule_source_sha256`

```c
FatooraStatus fatoora_zatca_rule_source_sha256(const FatooraZatcaRuleSource *self,
    char **out,
    FatooraError **error);
```

Hex SHA-256 digest of the pinned stylesheet.

### `fatoora_zatca_rule_source_free`

```c
void fatoora_zatca_rule_source_free(FatooraZatcaRuleSource *self);
```

Free the handle. Accepts `NULL`.
