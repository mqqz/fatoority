[All types](https://docs.fatoority.com/csharp/reference/api/)

# Address

Source: https://docs.fatoority.com/csharp/reference/api/Address/

A postal address.

```csharp
public class Address : IDisposable
```

## Create

### `Create`

```csharp
static Address Create(
    string countryCode,
    string city,
    string street,
    string buildingNumber,
    string postalCode,
    string? additionalStreet = null,
    string? additionalNumber = null,
    string? district = null
)
```

## Properties

| Property |
| --- |
| `string? Province { get; }` |
| `string City { get; }` |
| `string Street { get; }` |
| `string BuildingNumber { get; }` |
| `string PostalCode { get; }` |
| `string CountryCode { get; }` |
| `string? AdditionalStreet { get; }` |
| `string? AdditionalNumber { get; }` |
| `string? District { get; }` |

## Methods

### `WithProvince`

```csharp
Address WithProvince(string value)
```

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
