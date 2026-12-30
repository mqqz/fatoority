[All types](https://docs.fatoority.com/javascript/reference/api/)

# Csr

Source: https://docs.fatoority.com/javascript/reference/api/Csr/

A certificate signing request.

## Create

### `fromDer`

```ts
static fromDer(der: Uint8Array | readonly number[]): Csr
```

### `fromPem`

```ts
static fromPem(pem: string): Csr
```

Read a certificate request from PEM text (`BEGIN CERTIFICATE REQUEST`).

## Properties

| Property |
| --- |
| `subjectString: string` |

## Methods

### `toDer`

```ts
toDer(): Bytes
```

### `toPem`

```ts
toPem(): string
```

### `toBase64`

```ts
toBase64(): string
```

### `toPemBase64`

```ts
toPemBase64(): string
```

### `extensionValuesDer`

```ts
extensionValuesDer(): BytesList
```

### `publicKey`

```ts
publicKey(): PublicKey
```

The public key that the request asks a certificate for. Compare it with the public key of your signing key before you send a request that you saved: a one-time password is used up by the request. An error if it is not a secp256k1 key.

### `verify`

```ts
verify(): void
```

Checks that the request is signed by the private key of its public key. Reading a request from DER or PEM does not check this. An error if the request was changed, cut or signed with another key. It does not check the fields.
