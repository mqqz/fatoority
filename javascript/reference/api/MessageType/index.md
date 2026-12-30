[All types](https://docs.fatoority.com/javascript/reference/api/)

# MessageType

Source: https://docs.fatoority.com/javascript/reference/api/MessageType/

The `type` of a validation message.

`Unknown` marks a value this binding version does not recognize; read the verbatim wire value with the matching `...Raw` property.

## Values

| Value | Meaning |
| --- | --- |
| `MessageType.Unknown` |  |
| `MessageType.Info` | Wire value `INFO`. |
| `MessageType.Warning` | Wire value `WARNING`. |
| `MessageType.Error` | Wire value `ERROR`. |

## Properties

| Property |
| --- |
| `value: MessageTypeValue` |

## Types

### `MessageTypeValue`

```ts
type MessageTypeValue = 'Unknown' | 'Info' | 'Warning' | 'Error'
```

Variant names of `MessageType`, as returned by its `value`.
