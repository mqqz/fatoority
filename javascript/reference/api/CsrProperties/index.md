[All types](https://docs.fatoority.com/javascript/reference/api/)

# CsrProperties

Source: https://docs.fatoority.com/javascript/reference/api/CsrProperties/

The device and organization details that go into a certificate request.

## Create

### `create`

```ts
static create(
    commonName: string,
    serialNumber: string,
    organizationIdentifier: string,
    organizationUnitName: string,
    organizationName: string,
    countryName: string,
    invoiceType: string,
    locationAddress: string,
    industryBusinessCategory: string
): CsrProperties
```

### `fromStr`

```ts
static fromStr(properties: string): CsrProperties
```

Parse `csr.*` properties text.

## Methods

### `build`

```ts
build(key: SigningKey, env: Environment): Csr
```

### `beginSigning`

```ts
beginSigning(publicKey: PublicKey, env: Environment): PendingCsrSignature
```

Prepare a CSR for a key held by an external signer (HSM, KMS, ...).
