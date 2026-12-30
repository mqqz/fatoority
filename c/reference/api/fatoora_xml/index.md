[All types](https://docs.fatoority.com/c/reference/api/)

# fatoora_xml

Source: https://docs.fatoority.com/c/reference/api/fatoora_xml/

Functions that work on invoice XML text, without an invoice handle.

## Methods

### `fatoora_xml_begin_signing`

```c
FatooraStatus fatoora_xml_begin_signing(const char *xml,
    const FatooraCertificate *certificate,
    FatooraPendingXmlSignature **out,
    FatooraError **error);
```

### `fatoora_xml_begin_signing_at`

```c
FatooraStatus fatoora_xml_begin_signing_at(const char *xml,
    const FatooraCertificate *certificate,
    const char *signing_time,
    FatooraPendingXmlSignature **out,
    FatooraError **error);
```

### `fatoora_xml_validate_zatca`

```c
FatooraStatus fatoora_xml_validate_zatca(const char *xml,
    const char *options_json,
    FatooraZatcaValidationReport **out,
    FatooraError **error);
```

### `fatoora_xml_validate_zatca_with_previous_invoice_hash`

```c
FatooraStatus fatoora_xml_validate_zatca_with_previous_invoice_hash(const char *xml,
    const char *previous_invoice_hash,
    const char *evaluated_at,
    FatooraZatcaValidationReport **out,
    FatooraError **error);
```

### `fatoora_xml_validate`

```c
FatooraStatus fatoora_xml_validate(const char *xml,
    bool *out,
    FatooraError **error);
```

### `fatoora_xml_compute_invoice_hash`

```c
FatooraStatus fatoora_xml_compute_invoice_hash(const char *xml,
    char **out,
    FatooraError **error);
```

### `fatoora_xml_hash`

```c
FatooraStatus fatoora_xml_hash(const char *xml,
    char **out,
    FatooraError **error);
```

Deprecated: renamed to `fatoora_xml_compute_invoice_hash`.
