[All types](https://docs.fatoority.com/kotlin/reference/api/)

# Address

Source: https://docs.fatoority.com/kotlin/reference/api/Address/

A postal address.

```kotlin
class Address : AutoCloseable
```

## Create

### `create`

```kotlin
fun create(
    countryCode: String,
    city: String,
    street: String,
    buildingNumber: String,
    postalCode: String,
    additionalStreet: String? = null,
    additionalNumber: String? = null,
    district: String? = null
): Address
```

## Properties

| Property |
| --- |
| `province: String?` |
| `city: String` |
| `street: String` |
| `buildingNumber: String` |
| `postalCode: String` |
| `countryCode: String` |
| `additionalStreet: String?` |
| `additionalNumber: String?` |
| `district: String?` |

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.

### `withProvince`

```kotlin
fun withProvince(value: String): Address
```
