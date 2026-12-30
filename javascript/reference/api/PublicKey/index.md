[All types](https://docs.fatoority.com/javascript/reference/api/)

# PublicKey

Source: https://docs.fatoority.com/javascript/reference/api/PublicKey/

A secp256k1 public key, from a certificate or for building a CSR for an external key.

## Create

### `fromSpkiDer`

```ts
static fromSpkiDer(der: Uint8Array | readonly number[]): PublicKey
```

DER `SubjectPublicKeyInfo`, as returned by AWS KMS.

### `fromSpkiPem`

```ts
static fromSpkiPem(pem: string): PublicKey
```

PEM `SubjectPublicKeyInfo` (`BEGIN PUBLIC KEY`).

### `fromSec1`

```ts
static fromSec1(point: Uint8Array | readonly number[]): PublicKey
```

SEC1 point, uncompressed (65 bytes) or compressed (33 bytes).

## Methods

### `toSpkiDer`

```ts
toSpkiDer(): Bytes
```

DER `SubjectPublicKeyInfo`. Two keys are the same when these bytes are.

### `toSpkiPem`

```ts
toSpkiPem(): string
```

PEM `SubjectPublicKeyInfo` (`BEGIN PUBLIC KEY`).

### `toSec1`

```ts
toSec1(): Bytes
```

Uncompressed SEC1 point: the byte 4, then X and Y (65 bytes).
