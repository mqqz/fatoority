[All types](https://docs.fatoority.com/csharp/reference/api/)

# PaymentMeans

Source: https://docs.fatoority.com/csharp/reference/api/PaymentMeans/

A payment method code with optional instructions and account.

```csharp
public class PaymentMeans : IDisposable
```

## Create

### `Create`

```csharp
static PaymentMeans Create(string code, string? instruction = null)
```

## Properties

| Property |
| --- |
| `IReadOnlyList<string> InstructionNotes { get; }` Notes, such as the reason for a credit note. The items are copies: they stay valid after `Dispose`, and have nothing to dispose. |
| `nuint InstructionNotesLen { get; }` Deprecated: use `InstructionNotes`. |
| `string Code { get; }` |
| `string? InstructionNote { get; }` |
| `bool HasAccount { get; }` |
| `string? AccountIdentifier { get; }` |
| `string? PaymentTerms { get; }` |

## Methods

### `WithInstructionNote`

```csharp
PaymentMeans WithInstructionNote(string value)
```

### `InstructionNoteAt`

```csharp
string InstructionNoteAt(nuint index)
```

Deprecated: use `InstructionNotes`.

### `WithAccount`

```csharp
PaymentMeans WithAccount(string? id = null, string? terms = null)
```

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
