[All types](https://docs.fatoority.com/python/reference/api/)

# ZatcaRuleSource

Source: https://docs.fatoority.com/python/reference/api/ZatcaRuleSource/

The bundled stylesheet a business-rule stage ran, with its SHA-256.

## Constructor

### `ZatcaRuleSource`

```python
ZatcaRuleSource(stylesheet: str, sha256: str)
```

## Properties

| Property | Description |
| --- | --- |
| `stylesheet: str` | File name of the upstream rule stylesheet. |
| `sha256: str` | Hex SHA-256 digest of the pinned stylesheet. |
