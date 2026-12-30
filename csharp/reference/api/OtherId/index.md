[All types](https://docs.fatoority.com/csharp/reference/api/)

# OtherId

Source: https://docs.fatoority.com/csharp/reference/api/OtherId/

An identifier and its scheme, such as a commercial registration number.

```csharp
public class OtherId : IDisposable
```

## Properties

| Property |
| --- |
| `string Value { get; }` |
| `string? Scheme { get; }` |

## Methods

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
