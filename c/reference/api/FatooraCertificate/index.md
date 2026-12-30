[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraCertificate

Source: https://docs.fatoority.com/c/reference/api/FatooraCertificate/

An X.509 certificate, such as the one ZATCA issues to a device.

```c
typedef struct FatooraCertificate FatooraCertificate
```

## Create

### `fatoora_certificate_from_pem`

```c
FatooraStatus fatoora_certificate_from_pem(const char *pem,
    FatooraCertificate **out,
    FatooraError **error);
```

### `fatoora_certificate_from_der`

```c
FatooraStatus fatoora_certificate_from_der(const uint8_t *der,
    size_t der_len,
    FatooraCertificate **out,
    FatooraError **error);
```

### `fatoora_certificate_from_binary_security_token`

```c
FatooraStatus fatoora_certificate_from_binary_security_token(const char *token,
    FatooraCertificate **out,
    FatooraError **error);
```

Read the certificate in a stored `binarySecurityToken`, which ZATCA encodes in Base64 twice. Any other form is an error. With credentials, use their `certificate`.

## Methods

### `fatoora_certificate_to_der`

```c
FatooraStatus fatoora_certificate_to_der(const FatooraCertificate *self,
    FatooraBytes **out,
    FatooraError **error);
```

### `fatoora_certificate_to_pem`

```c
FatooraStatus fatoora_certificate_to_pem(const FatooraCertificate *self,
    char **out,
    FatooraError **error);
```

### `fatoora_certificate_subject`

```c
FatooraStatus fatoora_certificate_subject(const FatooraCertificate *self,
    char **out,
    FatooraError **error);
```

Subject distinguished name (RFC 4514).

### `fatoora_certificate_issuer`

```c
FatooraStatus fatoora_certificate_issuer(const FatooraCertificate *self,
    char **out,
    FatooraError **error);
```

Issuer distinguished name (RFC 4514).

### `fatoora_certificate_serial_number`

```c
FatooraStatus fatoora_certificate_serial_number(const FatooraCertificate *self,
    char **out,
    FatooraError **error);
```

Serial number in decimal.

### `fatoora_certificate_not_before`

```c
FatooraStatus fatoora_certificate_not_before(const FatooraCertificate *self,
    char **out,
    FatooraError **error);
```

Start of the validity period, RFC 3339 in UTC.

### `fatoora_certificate_not_after`

```c
FatooraStatus fatoora_certificate_not_after(const FatooraCertificate *self,
    char **out,
    FatooraError **error);
```

End of the validity period (inclusive), RFC 3339 in UTC.

### `fatoora_certificate_vat_number`

```c
FatooraStatus fatoora_certificate_vat_number(const FatooraCertificate *self,
    char **out,
    FatooraError **error);
```

VAT registration number from the SAN directory name `UID`, if present.

### `fatoora_certificate_invoice_types`

```c
FatooraStatus fatoora_certificate_invoice_types(const FatooraCertificate *self,
    char **out,
    FatooraError **error);
```

Invoice-type flags from the SAN directory name `title`, such as `1100`, if present.

### `fatoora_certificate_permits_standard_invoices`

```c
FatooraStatus fatoora_certificate_permits_standard_invoices(const FatooraCertificate *self,
    bool *out,
    FatooraError **error);
```

### `fatoora_certificate_permits_simplified_invoices`

```c
FatooraStatus fatoora_certificate_permits_simplified_invoices(const FatooraCertificate *self,
    bool *out,
    FatooraError **error);
```

### `fatoora_certificate_public_key_spki_der`

```c
FatooraStatus fatoora_certificate_public_key_spki_der(const FatooraCertificate *self,
    FatooraBytes **out,
    FatooraError **error);
```

The DER `SubjectPublicKeyInfo` of the key, whatever kind of key it is. Two certificates have the same key when these bytes are the same. `public_key` only reads a secp256k1 key; the certificate on a cleared invoice can have another kind.

### `fatoora_certificate_public_key`

```c
FatooraStatus fatoora_certificate_public_key(const FatooraCertificate *self,
    FatooraPublicKey **out,
    FatooraError **error);
```

The public key. An error if it is not a secp256k1 key.

### `fatoora_certificate_free`

```c
void fatoora_certificate_free(FatooraCertificate *self);
```

Free the handle. Accepts `NULL`.
