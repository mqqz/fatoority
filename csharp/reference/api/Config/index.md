[All types](https://docs.fatoority.com/csharp/reference/api/)

# Config

Source: https://docs.fatoority.com/csharp/reference/api/Config/

Selects the ZATCA environment.

```csharp
public class Config : IDisposable
```

## Create

### `Create`

```csharp
static Config Create(ZatcaEnvironment env)
```

## Properties

| Property |
| --- |
| `ZatcaEnvironment Env { get; }` |

## Methods

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
