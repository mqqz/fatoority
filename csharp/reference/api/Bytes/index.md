[All types](https://docs.fatoority.com/csharp/reference/api/)

# Bytes

Source: https://docs.fatoority.com/csharp/reference/api/Bytes/

Binary output owned by the library.

```csharp
public class Bytes : IDisposable
```

## Methods

### `ToArray`

```csharp
byte[] ToArray()
```

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
