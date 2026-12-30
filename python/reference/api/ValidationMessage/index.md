[All types](https://docs.fatoority.com/python/reference/api/)

# ValidationMessage

Source: https://docs.fatoority.com/python/reference/api/ValidationMessage/

One message in a ZATCA response.

## Properties

| Property |
| --- |
| `message_type: Optional[MessageType]` The parsed message `type`, or null when the message has none. |
| `code: Optional[str]` |
| `category: Optional[str]` |
| `message: Optional[str]` |
| `status: Optional[ValidationStatus]` The parsed message `status`, or null when the message has none. |

## Methods

### `close`

```python
close() -> None
```

Release the native object. Safe to call twice; `with` calls it for you.
