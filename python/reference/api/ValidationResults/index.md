[All types](https://docs.fatoority.com/python/reference/api/)

# ValidationResults

Source: https://docs.fatoority.com/python/reference/api/ValidationResults/

The messages in a ZATCA response.

## Properties

| Property |
| --- |
| `status: Optional[ValidationStatus]` The parsed overall status, or null when the response has none. |
| `info_messages: list[ValidationMessage]` |
| `warning_messages: list[ValidationMessage]` |
| `error_messages: list[ValidationMessage]` |

## Methods

### `close`

```python
close() -> None
```

Release the native object. Safe to call twice; `with` calls it for you.
