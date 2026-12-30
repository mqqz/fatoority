[All types](https://docs.fatoority.com/javascript/reference/api/)

# SigningKey

Source: https://docs.fatoority.com/javascript/reference/api/SigningKey/

A secp256k1 private key.

## Create

### `generate`

```ts
static generate(): SigningKey
```

### `fromPem`

```ts
static fromPem(pem: string): SigningKey
```

### `fromDer`

```ts
static fromDer(der: Uint8Array | readonly number[]): SigningKey
```

## Methods

### `toPem`

```ts
toPem(): string
```

### `toDer`

```ts
toDer(): Bytes
```

### `publicKey`

```ts
publicKey(): PublicKey
```

The public key of this private key. It is not secret. Compare it with the public key of a certificate request or of a certificate to see that they belong to this key: two keys are the same when their DER bytes are.
