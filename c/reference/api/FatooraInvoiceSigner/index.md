[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraInvoiceSigner

Source: https://docs.fatoority.com/c/reference/api/FatooraInvoiceSigner/

Signs invoices with a certificate and its matching private key.

```c
typedef struct FatooraInvoiceSigner FatooraInvoiceSigner
```

## Create

### `fatoora_invoice_signer_from_pem`

```c
FatooraStatus fatoora_invoice_signer_from_pem(const char *cert_pem,
    const char *key_pem,
    FatooraInvoiceSigner **out,
    FatooraError **error);
```

### `fatoora_invoice_signer_from_der`

```c
FatooraStatus fatoora_invoice_signer_from_der(const uint8_t *cert_der,
    size_t cert_der_len,
    const uint8_t *key_der,
    size_t key_der_len,
    FatooraInvoiceSigner **out,
    FatooraError **error);
```

### `fatoora_invoice_signer_new`

```c
FatooraStatus fatoora_invoice_signer_new(const FatooraCertificate *certificate,
    const FatooraSigningKey *key,
    FatooraInvoiceSigner **out,
    FatooraError **error);
```

## Methods

### `fatoora_invoice_signer_certificate`

```c
FatooraStatus fatoora_invoice_signer_certificate(const FatooraInvoiceSigner *self,
    FatooraCertificate **out,
    FatooraError **error);
```

The signing certificate.

### `fatoora_invoice_signer_sign`

```c
FatooraStatus fatoora_invoice_signer_sign(const FatooraInvoiceSigner *self,
    FatooraFinalizedInvoice *invoice,
    FatooraSignedInvoice **out,
    FatooraError **error);
```

### `fatoora_invoice_signer_sign_at`

```c
FatooraStatus fatoora_invoice_signer_sign_at(const FatooraInvoiceSigner *self,
    FatooraFinalizedInvoice *invoice,
    const char *signing_time,
    FatooraSignedInvoice **out,
    FatooraError **error);
```

### `fatoora_invoice_signer_sign_xml`

```c
FatooraStatus fatoora_invoice_signer_sign_xml(const FatooraInvoiceSigner *self,
    const char *xml,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_signer_sign_xml_at`

```c
FatooraStatus fatoora_invoice_signer_sign_xml_at(const FatooraInvoiceSigner *self,
    const char *xml,
    const char *signing_time,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_signer_free`

```c
void fatoora_invoice_signer_free(FatooraInvoiceSigner *self);
```

Free the handle. Accepts `NULL`.
