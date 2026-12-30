[All types](https://docs.fatoority.com/javascript/reference/api/)

# FinalizedInvoice

Source: https://docs.fatoority.com/javascript/reference/api/FinalizedInvoice/

A built, unsigned invoice with calculated totals.

## Create

### `fromXml`

```ts
static fromXml(value: string): FinalizedInvoice
```

## Properties

| Property |
| --- |
| `hash: string` Deprecated: renamed to `computeInvoiceHash`. |
| `xml: string` |

## Methods

### `data`

```ts
data(): InvoiceData
```

### `totals`

```ts
totals(): InvoiceTotals
```

### `ensureChainPosition`

```ts
ensureChainPosition(position: ChainPosition): void
```

Fail unless the invoice has the position's counter and previous hash.

The error has an issue for each value that differs. Nothing else is checked.

### `computeInvoiceHash`

```ts
computeInvoiceHash(): string
```

The Base64 invoice hash of this invoice's XML, calculated on each call. Signing does not change it. For an invoice read from XML, this is the hash of the XML written again, which can differ from the hash of the source text.

### `beginSigning`

```ts
beginSigning(certificate: Certificate): PendingInvoiceSignature
```

Signs at the host's current time: the certificate must be valid then.

### `beginSigningAt`

```ts
beginSigningAt(
    certificate: Certificate,
    signingTime: Date | string
): PendingInvoiceSignature
```

`begin_signing` at a time that you give (RFC 3339) instead of the time of the system clock. The certificate must be valid at that time, and it is the signing time in the invoice. For an application that decides with another clock, such as its database, and for tests. JavaScript's `begin_signing` passes the time of the host, because WASM has no clock.
