[All types](https://docs.fatoority.com/csharp/reference/api/)

# LocallyValidatedInvoice

Source: https://docs.fatoority.com/csharp/reference/api/LocallyValidatedInvoice/

A signed invoice that passed the strict local check before issuance.

```csharp
public class LocallyValidatedInvoice : IDisposable
```

## Properties

| Property | Description |
| --- | --- |
| `IReadOnlyList<ZatcaFindingData> Warnings { get; }` | Every warning: those of the profile report, then those about the certificate. The items are copies: they stay valid after `Dispose`, and have nothing to dispose. |

## Methods

### `Invoice`

```csharp
SignedInvoice Invoice()
```

The invoice that was checked, with exactly the same XML.

### `Report`

```csharp
IssuanceReport Report()
```

The whole evidence, to store. Its outcome is always `Passed`.

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
