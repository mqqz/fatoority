[All types](https://docs.fatoority.com/python/reference/api/)

# Address

Source: https://docs.fatoority.com/python/reference/api/Address/

A postal address.

The constructor checks the country code and normalizes it to its ISO 3166-1 alpha-3 form (`"SA"` becomes `"SAU"`). Another part can be empty text if you do not have it.

## Constructor

### `Address`

```python
Address(
    country_code: str,
    city: str,
    street: str,
    building_number: str,
    postal_code: str,
    additional_street: Optional[str] = None,
    additional_number: Optional[str] = None,
    district: Optional[str] = None,
    province: Optional[str] = None
)
```

## Properties

| Property |
| --- |
| `country_code: str` |
| `city: str` |
| `street: str` |
| `building_number: str` |
| `postal_code: str` |
| `additional_street: Optional[str]` |
| `additional_number: Optional[str]` |
| `district: Optional[str]` |
| `province: Optional[str]` |

## Methods

### `with_province`

```python
with_province(province: str) -> Address
```

Return a copy with `province` (the country subdivision) set.
