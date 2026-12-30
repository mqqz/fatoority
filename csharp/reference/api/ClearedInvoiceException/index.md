[All types](https://docs.fatoority.com/csharp/reference/api/)

# ClearedInvoiceException

Source: https://docs.fatoority.com/csharp/reference/api/ClearedInvoiceException/

The cleared invoice in a response is unreadable or not the submitted one, or its signature could not be verified (code 3).

It does not mean that ZATCA rejected the invoice, so do not issue the invoice again. `ClearedInvoice.VerifySignature` sends nothing, so its exception has no `FatooraException.HttpStatus`.

```csharp
public class ClearedInvoiceException : ParseException
```

## Constructor

### `ClearedInvoiceException`

```csharp
ClearedInvoiceException(string message, string detailsJson = "{}")
```

## Properties

| Property | Description |
| --- | --- |
| `string Reason { get; }` | What is wrong, such as `invalid_xml` or `invoice_hash_mismatch`. New reasons can appear in any version. |
| `string? Field { get; }` | The field that differs, such as `seller`, if `Reason` is `field_mismatch`, otherwise `null`. |
