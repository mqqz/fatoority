[All types](https://docs.fatoority.com/javascript/reference/api/)

# PendingInvoiceSignature

Source: https://docs.fatoority.com/javascript/reference/api/PendingInvoiceSignature/

An invoice prepared for an external signer. Sign `prehash` as-is, then finish.

## Methods

### `prehash`

```ts
prehash(): Uint8Array
```

The exact 32 bytes to sign with ECDSA secp256k1. Do not hash them again.

### `finishDer`

```ts
finishDer(signature: Uint8Array | readonly number[]): SignedInvoice
```

Finish with a DER ECDSA signature. Consumes the pending signature, even on failure.

### `finishRaw`

```ts
finishRaw(signature: Uint8Array | readonly number[]): SignedInvoice
```

Finish with a raw 64-byte `r ‖ s` signature. Consumes the pending signature, even on failure.
