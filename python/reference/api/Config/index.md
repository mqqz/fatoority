[All types](https://docs.fatoority.com/python/reference/api/)

# Config

Source: https://docs.fatoority.com/python/reference/api/Config/

Selects the ZATCA environment.

## Constructor

### `Config`

```python
Config(env: Environment=Environment.NON_PRODUCTION)
```

## Properties

| Property |
| --- |
| `env: Environment` |

## Methods

### `close`

```python
close() -> None
```

Release the native object. Safe to call twice; `with` calls it for you.
