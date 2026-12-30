[All types](https://docs.fatoority.com/javascript/reference/api/)

# InvoiceSigner

Source: https://docs.fatoority.com/javascript/reference/api/InvoiceSigner/

Signs invoices with a certificate and its matching private key.

## Create

### `fromPem`

```ts
static fromPem(certPem: string, keyPem: string): InvoiceSigner
```

### `fromDer`

```ts
static fromDer(
    certDer: Uint8Array | readonly number[],
    keyDer: Uint8Array | readonly number[]
): InvoiceSigner
```

### `create`

```ts
static create(certificate: Certificate, key: SigningKey): InvoiceSigner
```

Combine a certificate with its private key; rejects a key that does not match.

## Methods

### `certificate`

```ts
certificate(): Certificate
```

The signing certificate.

### `sign`

```ts
sign(invoice: FinalizedInvoice): SignedInvoice
```

Signs at the host's current time: the certificate must be valid then.

### `signAt`

```ts
signAt(invoice: FinalizedInvoice, signingTime: Date | string): SignedInvoice
```

`sign` at a time that you give (RFC 3339) instead of the time of the system clock. The certificate must be valid at that time, and it is the signing time in the invoice. For an application that decides with another clock, such as its database, and for tests. JavaScript's `sign` passes the time of the host, because WASM has no clock.

### `signXml`

```ts
signXml(xml: string): string
```

Signs at the host's current time: the certificate must be valid then.

### `signXmlAt`

```ts
signXmlAt(xml: string, signingTime: Date | string): string
```

`sign_xml` at a time that you give (RFC 3339) instead of the time of the system clock. The certificate must be valid at that time, and it is the signing time in the invoice. For an application that decides with another clock, such as its database, and for tests. JavaScript's `sign_xml` passes the time of the host, because WASM has no clock.
