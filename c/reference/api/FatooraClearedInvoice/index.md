[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraClearedInvoice

Source: https://docs.fatoority.com/c/reference/api/FatooraClearedInvoice/

The invoice that ZATCA returned for a clearance request, matched with the submitted one.

```c
typedef struct FatooraClearedInvoice FatooraClearedInvoice
```

## Methods

### `fatoora_cleared_invoice_xml`

```c
FatooraStatus fatoora_cleared_invoice_xml(const FatooraClearedInvoice *self,
    char **out,
    FatooraError **error);
```

The exact XML that ZATCA returned. Store it without changes.

### `fatoora_cleared_invoice_uuid`

```c
FatooraStatus fatoora_cleared_invoice_uuid(const FatooraClearedInvoice *self,
    char **out,
    FatooraError **error);
```

The UUID, the same as in the submitted invoice.

### `fatoora_cleared_invoice_invoice_hash`

```c
FatooraStatus fatoora_cleared_invoice_invoice_hash(const FatooraClearedInvoice *self,
    char **out,
    FatooraError **error);
```

The invoice hash of the returned XML, the same as of the submitted invoice.

### `fatoora_cleared_invoice_qr_code`

```c
FatooraStatus fatoora_cleared_invoice_qr_code(const FatooraClearedInvoice *self,
    char **out,
    FatooraError **error);
```

The QR code to print on the invoice, in Base64.

### `fatoora_cleared_invoice_verify_signature`

```c
FatooraStatus fatoora_cleared_invoice_verify_signature(const FatooraClearedInvoice *self,
    FatooraError **error);
```

Verify the new signature with the certificate inside the XML.

Success does not mean that the certificate is from ZATCA: its issuer, expiry and revocation are not checked. This always fails for an invoice from the developer sandbox, whose sample certificate does not belong to the signature.

### `fatoora_cleared_invoice_signer_certificate`

```c
FatooraStatus fatoora_cleared_invoice_signer_certificate(const FatooraClearedInvoice *self,
    FatooraCertificate **out,
    FatooraError **error);
```

The certificate that is next to the new signature in the XML, to record who signed or to notice that the key changed. It is read and not checked: `verify_signature` says whether its key made the signature, and nothing says that it is ZATCA's. Compare `public_key_spki_der` of the certificates: the simulation signs with a P-256 key, for which `public_key` is an error. An error if the XML does not have exactly one certificate that can be read.

### `fatoora_cleared_invoice_free`

```c
void fatoora_cleared_invoice_free(FatooraClearedInvoice *self);
```

Free the handle. Accepts `NULL`.
