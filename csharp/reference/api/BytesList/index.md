[All types](https://docs.fatoority.com/csharp/reference/api/)

# BytesList

Source: https://docs.fatoority.com/csharp/reference/api/BytesList/

A list of binary values.

```csharp
public class BytesList : IDisposable
```

## Properties

| Property |
| --- |
| `nuint Len { get; }` Deprecated: use `ToList()`. |
| `bool IsEmpty { get; }` |

## Methods

### `Get`

```csharp
Bytes Get(nuint index)
```

Deprecated: use `ToList()`.

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.

### `ToList`

```csharp
IReadOnlyList<byte[]> ToList()
```

Copies all the values. The arrays stay valid after `Dispose`.
