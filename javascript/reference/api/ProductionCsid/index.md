[All types](https://docs.fatoority.com/javascript/reference/api/)

# ProductionCsid

Source: https://docs.fatoority.com/javascript/reference/api/ProductionCsid/

Production-type credentials, used for reporting and clearance.

## Create

### `create`

```ts
static create(
    environment: Environment,
    requestId: string | null,
    token: string,
    secret: string
): ProductionCsid
```

### `decodeResponse`

```ts
static decodeResponse(
    environment: Environment,
    response: HttpResponse
): ProductionCsid
```

Decode the response to a first production credential request, for example one stored before a restart. Decode a renewal with `RenewalOutcome` instead. `environment` is the one the request went to: the response does not say it. An error status is read from the status alone if the body is not complete. The body has the token and secret, so protect it like the credentials.

## Properties

| Property |
| --- |
| `env: Environment` |
| `requestId: string \| null` |
| `binarySecurityToken: string` |
| `secret: string` |

## Methods

### `certificate`

```ts
certificate(): Certificate
```

The certificate in the binary security token, to sign invoices with or to check its expiry.
