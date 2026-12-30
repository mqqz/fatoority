[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraSignedInvoice

Source: https://docs.fatoority.com/c/reference/api/FatooraSignedInvoice/

A signed invoice: the exact signed XML with its hash, signature and QR payload.

```c
typedef struct FatooraSignedInvoice FatooraSignedInvoice
```

## Create

### `fatoora_signed_invoice_from_xml`

```c
FatooraStatus fatoora_signed_invoice_from_xml(const char *value,
    FatooraSignedInvoice **out,
    FatooraError **error);
```

### `fatoora_signed_invoice_from_file`

```c
FatooraStatus fatoora_signed_invoice_from_file(const char *value,
    FatooraSignedInvoice **out,
    FatooraError **error);
```

### `fatoora_signed_invoice_from_submission_json`

```c
FatooraStatus fatoora_signed_invoice_from_submission_json(const char *json,
    FatooraSignedInvoice **out,
    FatooraError **error);
```

Read a signed invoice from its submission JSON, as written here or with `fatoora invoice-request`. The invoice keeps the exact XML and passes the same checks as signed XML. The UUID and the hash in the JSON must be those of the XML. Changes that the invoice hash leaves out, such as other line endings or comments, are not noticed.

## Methods

### `fatoora_signed_invoice_data`

```c
FatooraStatus fatoora_signed_invoice_data(const FatooraSignedInvoice *self,
    FatooraInvoiceData **out,
    FatooraError **error);
```

### `fatoora_signed_invoice_totals`

```c
FatooraStatus fatoora_signed_invoice_totals(const FatooraSignedInvoice *self,
    FatooraInvoiceTotals **out,
    FatooraError **error);
```

### `fatoora_signed_invoice_ensure_chain_position`

```c
FatooraStatus fatoora_signed_invoice_ensure_chain_position(const FatooraSignedInvoice *self,
    const FatooraChainPosition *position,
    FatooraError **error);
```

Fail unless the invoice has the position's counter and previous hash.

The error has an issue for each value that differs. Nothing else is checked.

### `fatoora_signed_invoice_validate_for_issuance`

```c
FatooraStatus fatoora_signed_invoice_validate_for_issuance(const FatooraSignedInvoice *self,
    const FatooraChainPosition *position,
    const char *evaluated_at,
    FatooraLocallyValidatedInvoice **out,
    FatooraError **error);
```

Check the invoice strictly, as the last step before you issue and send it.

Runs every stage of the local ZATCA profile that applies, and checks that the invoice has the counter and previous hash of `position`, and that the signing certificate has the VAT number of the seller (the buyer, if self-billed), permits this type of invoice and is within its validity period. A certificate that states no VAT number or no invoice types gives a warning. Throws an `IssuanceValidationError` with every finding if a check finds an error.

Success does not mean that ZATCA accepts the invoice.

### `fatoora_signed_invoice_compute_invoice_hash`

```c
FatooraStatus fatoora_signed_invoice_compute_invoice_hash(const FatooraSignedInvoice *self,
    char **out,
    FatooraError **error);
```

The Base64 invoice hash, calculated from the signed XML on each call. It always equals the stored hash, which needs no calculation.

### `fatoora_signed_invoice_hash`

```c
FatooraStatus fatoora_signed_invoice_hash(const FatooraSignedInvoice *self,
    char **out,
    FatooraError **error);
```

Deprecated: renamed to `fatoora_signed_invoice_compute_invoice_hash`.

### `fatoora_signed_invoice_xml`

```c
FatooraStatus fatoora_signed_invoice_xml(const FatooraSignedInvoice *self,
    char **out,
    FatooraError **error);
```

### `fatoora_signed_invoice_qr_code`

```c
FatooraStatus fatoora_signed_invoice_qr_code(const FatooraSignedInvoice *self,
    char **out,
    FatooraError **error);
```

### `fatoora_signed_invoice_signature`

```c
FatooraStatus fatoora_signed_invoice_signature(const FatooraSignedInvoice *self,
    char **out,
    FatooraError **error);
```

### `fatoora_signed_invoice_public_key`

```c
FatooraStatus fatoora_signed_invoice_public_key(const FatooraSignedInvoice *self,
    char **out,
    FatooraError **error);
```

The public key of the signing certificate as Base64 DER text, not a `PublicKey`.

### `fatoora_signed_invoice_invoice_hash`

```c
FatooraStatus fatoora_signed_invoice_invoice_hash(const FatooraSignedInvoice *self,
    char **out,
    FatooraError **error);
```

The Base64 invoice hash stored in the signed XML. The next invoice needs it as its previous invoice hash. Signing and reading signed XML fail unless it matches the content. ZATCA's clearance does not change it.

### `fatoora_signed_invoice_to_xml_base64`

```c
FatooraStatus fatoora_signed_invoice_to_xml_base64(const FatooraSignedInvoice *self,
    char **out,
    FatooraError **error);
```

### `fatoora_signed_invoice_to_submission_json`

```c
FatooraStatus fatoora_signed_invoice_to_submission_json(const FatooraSignedInvoice *self,
    char **out,
    FatooraError **error);
```

The JSON body that ZATCA receives when the invoice is reported, cleared or checked for compliance: the invoice hash, the UUID and the exact signed XML in Base64. It has no credentials, but it does contain the whole invoice, so do not log it. The order of the fields and the spacing may change between versions of this library.

### `fatoora_signed_invoice_issuer`

```c
FatooraStatus fatoora_signed_invoice_issuer(const FatooraSignedInvoice *self,
    char **out,
    FatooraError **error);
```

### `fatoora_signed_invoice_serial`

```c
FatooraStatus fatoora_signed_invoice_serial(const FatooraSignedInvoice *self,
    char **out,
    FatooraError **error);
```

### `fatoora_signed_invoice_cert_hash`

```c
FatooraStatus fatoora_signed_invoice_cert_hash(const FatooraSignedInvoice *self,
    char **out,
    FatooraError **error);
```

### `fatoora_signed_invoice_signed_props_hash`

```c
FatooraStatus fatoora_signed_invoice_signed_props_hash(const FatooraSignedInvoice *self,
    char **out,
    FatooraError **error);
```

### `fatoora_signed_invoice_signing_time`

```c
FatooraStatus fatoora_signed_invoice_signing_time(const FatooraSignedInvoice *self,
    char **out,
    FatooraError **error);
```

### `fatoora_signed_invoice_zatca_key_signature`

```c
FatooraStatus fatoora_signed_invoice_zatca_key_signature(const FatooraSignedInvoice *self,
    char **out,
    FatooraError **error);
```

Base64 signature value of the signing certificate, or null when absent.

### `fatoora_signed_invoice_into_xml`

```c
FatooraStatus fatoora_signed_invoice_into_xml(FatooraSignedInvoice *self,
    char **out,
    FatooraError **error);
```

### `fatoora_signed_invoice_free`

```c
void fatoora_signed_invoice_free(FatooraSignedInvoice *self);
```

Free the handle. Accepts `NULL`.
