[All types](https://docs.fatoority.com/javascript/reference/api/)

# Certificate

Source: https://docs.fatoority.com/javascript/reference/api/Certificate/

One X.509 certificate, such as a ZATCA CSID.

## Create

### `fromPem`

```ts
static fromPem(pem: string): Certificate
```

### `fromDer`

```ts
static fromDer(der: Uint8Array | readonly number[]): Certificate
```

### `fromBinarySecurityToken`

```ts
static fromBinarySecurityToken(token: string): Certificate
```

Read the certificate in a stored `binarySecurityToken`, which ZATCA encodes in Base64 twice. Any other form is an error. With credentials, use their `certificate`.

## Properties

| Property | Description |
| --- | --- |
| `subject: string` | Subject distinguished name (RFC 4514). |
| `issuer: string` | Issuer distinguished name (RFC 4514). |
| `serialNumber: string` | Serial number in decimal. |
| `notBefore: string` | Start of the validity period, RFC 3339 in UTC. |
| `notAfter: string` | End of the validity period (inclusive), RFC 3339 in UTC. |
| `vatNumber: string \| null` | VAT registration number from the SAN directory name `UID`, if present. |
| `invoiceTypes: string \| null` | Invoice-type flags from the SAN directory name `title`, such as `1100`, if present. |
| `permitsStandardInvoices: boolean` |  |
| `permitsSimplifiedInvoices: boolean` |  |

## Methods

### `toDer`

```ts
toDer(): Bytes
```

### `toPem`

```ts
toPem(): string
```

### `publicKeySpkiDer`

```ts
publicKeySpkiDer(): Bytes
```

The DER `SubjectPublicKeyInfo` of the key, whatever kind of key it is. Two certificates have the same key when these bytes are the same. `public_key` only reads a secp256k1 key; the certificate on a cleared invoice can have another kind.

### `publicKey`

```ts
publicKey(): PublicKey
```

The public key. An error if it is not a secp256k1 key.
