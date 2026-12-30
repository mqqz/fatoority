[All types](https://docs.fatoority.com/csharp/reference/api/)

# PaymentMeansData

Source: https://docs.fatoority.com/csharp/reference/api/PaymentMeansData/

A means of payment.

Plain data copied from `PaymentMeans`, with nothing to dispose.

```csharp
public sealed record PaymentMeansData
```

## Properties

| Property | Description |
| --- | --- |
| `string Code { get; }` | The UNTDID 4461 code, such as `10` for cash. |
| `string? InstructionNote { get; }` | The first of the notes, or `null` when there is none. |
| `bool HasAccount { get; }` | Whether the XML states a payee account, even an empty one. |
| `string? AccountIdentifier { get; }` | The payee's account, such as an IBAN. |
| `string? PaymentTerms { get; }` | The payment terms. |
| `IReadOnlyList<string> InstructionNotes { get; }` | Notes, such as the reason for a credit note. |
