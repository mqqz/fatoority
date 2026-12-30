[All types](https://docs.fatoority.com/javascript/reference/api/)

# PendingXmlSignature

Source: https://docs.fatoority.com/javascript/reference/api/PendingXmlSignature/

Invoice XML prepared for an external signer. Sign `prehash` as-is, then finish.

## Methods

### `prehash`

```ts
prehash(): Uint8Array
```

The exact 32 bytes to sign with ECDSA secp256k1. Do not hash them again.

### `finishDer`

```ts
finishDer(signature: Uint8Array | readonly number[]): string
```

Finish with a DER ECDSA signature and return the signed XML. Consumes the pending signature.

### `finishRaw`

```ts
finishRaw(signature: Uint8Array | readonly number[]): string
```

Finish with a raw 64-byte `r ‖ s` signature and return the signed XML. Consumes the pending signature.
