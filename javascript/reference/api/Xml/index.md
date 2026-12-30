[All types](https://docs.fatoority.com/javascript/reference/api/)

# Xml

Source: https://docs.fatoority.com/javascript/reference/api/Xml/

Validates, hashes and signs invoice XML text.

## Functions

### `validate`

```ts
static validate(xml: string): boolean
```

Check the XML against the UBL schema and business rules; throws on failure.

### `computeInvoiceHash`

```ts
static computeInvoiceHash(xml: string): string
```

Calculate the Base64 invoice hash of invoice XML, signed or not. The next invoice needs it as its previous invoice hash. It is not a checksum of the text: the signature and the QR code are left out. This does not check the signature or the hash inside the invoice; `SignedInvoice.fromXml` does.

### `hash`

```ts
static hash(xml: string): string
```

Deprecated: renamed to `computeInvoiceHash`.

### `validateZatca`

```ts
static validateZatca(
    xml: string,
    options?: ZatcaValidationOptions | string | null
): ZatcaValidationReport
```

Run the local ZATCA validation profile. Inspect `isValid` before acceptance. `options` may also be the raw options JSON string (`previous_invoice_hash`, `evaluated_at`). The host clock is used when no instant is given.

### `beginSigning`

```ts
static beginSigning(xml: string, certificate: Certificate): PendingXmlSignature
```

Prepare invoice XML for an external signer (HSM, KMS). Sign `prehash()` as-is, then call `finishDer` or `finishRaw`. Uses the host clock for the certificate validity check.

### `beginSigningAt`

```ts
static beginSigningAt(
    xml: string,
    certificate: Certificate,
    signingTime: Date | string
): PendingXmlSignature
```

`beginSigning` at a time that you give instead of the host's current time, for an application that decides with another clock, such as its database, and for tests. The certificate must be valid then, and it is the signing time in the invoice, which states it in UTC and whole seconds.
