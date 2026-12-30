[All types](https://docs.fatoority.com/python/reference/api/)

# Party

Source: https://docs.fatoority.com/python/reference/api/Party/

A seller or buyer.

`vat_id` and the entries of `identifiers` accept an `Identifier` or a plain string. The first of `identifiers` is the party's main other identifier (`other_id`); the rest are additional identifiers.

## Constructor

### `Party`

```python
Party(
    name: str,
    address: Optional[Address] = None,
    vat_id: Optional[Identifier] = None,
    identifiers: tuple[Identifier, ...] = ()
)
```

## Properties

| Property |
| --- |
| `name: str` |
| `address: Optional[Address]` |
| `vat_id: Optional[Identifier]` |
| `identifiers: tuple[Identifier, ...]` Identifiers other than the VAT number. |
| `other_id: Optional[Identifier]` The first identifier, or `None`. |
