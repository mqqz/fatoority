[All types](https://docs.fatoority.com/java/reference/api/)

# Address

Source: https://docs.fatoority.com/java/reference/api/Address/

A postal address.

```java
class Address implements AutoCloseable
```

## Create

### `create`

```java
static Address create(
    String countryCode,
    String city,
    String street,
    String buildingNumber,
    String postalCode
)
static Address create(
    String countryCode,
    String city,
    String street,
    String buildingNumber,
    String postalCode,
    String additionalStreet,
    String additionalNumber,
    String district
)
```

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `getProvince`

```java
String getProvince()
```

### `getCity`

```java
String getCity()
```

### `getStreet`

```java
String getStreet()
```

### `getBuildingNumber`

```java
String getBuildingNumber()
```

### `getPostalCode`

```java
String getPostalCode()
```

### `getCountryCode`

```java
String getCountryCode()
```

### `getAdditionalStreet`

```java
String getAdditionalStreet()
```

### `getAdditionalNumber`

```java
String getAdditionalNumber()
```

### `getDistrict`

```java
String getDistrict()
```

### `withProvince`

```java
Address withProvince(String value)
```
