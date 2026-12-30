[All types](https://docs.fatoority.com/csharp/reference/api/)

# Party

Source: https://docs.fatoority.com/csharp/reference/api/Party/

A seller or buyer.

```csharp
public class Party : IDisposable
```

## Properties

| Property | Description |
| --- | --- |
| `IReadOnlyList<OtherIdData> Identifiers { get; }` | Identifiers other than the VAT number. The items are copies: they stay valid after `Dispose`, and have nothing to dispose. |
| `nuint IdentifiersLen { get; }` | Deprecated: use `Identifiers`. |
| `string Name { get; }` |  |

## Methods

### `Identifier`

```csharp
OtherId Identifier(nuint index)
```

Deprecated: use `Identifiers`.

### `Address`

```csharp
Address? Address()
```

### `VatId`

```csharp
VatId? VatId()
```

### `OtherId`

```csharp
OtherId? OtherId()
```

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
