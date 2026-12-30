[All types](https://docs.fatoority.com/javascript/reference/api/)

# Address

Source: https://docs.fatoority.com/javascript/reference/api/Address/

A postal address.

## Create

### `create`

```ts
static create(
    countryCode: string,
    city: string,
    street: string,
    buildingNumber: string,
    postalCode: string,
    additionalStreet?: string | null,
    additionalNumber?: string | null,
    district?: string | null
): Address
```

## Properties

| Property |
| --- |
| `province: string \| null` |
| `city: string` |
| `street: string` |
| `buildingNumber: string` |
| `postalCode: string` |
| `countryCode: string` |
| `additionalStreet: string \| null` |
| `additionalNumber: string \| null` |
| `district: string \| null` |

## Methods

### `withProvince`

```ts
withProvince(value: string): Address
```
