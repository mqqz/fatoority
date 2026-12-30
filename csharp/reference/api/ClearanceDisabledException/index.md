[All types](https://docs.fatoority.com/csharp/reference/api/)

# ClearanceDisabledException

Source: https://docs.fatoority.com/csharp/reference/api/ClearanceDisabledException/

ZATCA answered a clearance request with HTTP 303 and its message that clearance is disabled (code 10).

The invoice is neither cleared nor reported. Pass the same signed invoice to `ZatcaClient.ReportStandardInvoice`; the client never does that on its own. Any other HTTP 303 is an `ApiException`. Only the English message is recognised, so do not ask for Arabic messages when you clear.

```csharp
public class ClearanceDisabledException : ApiException
```

## Constructor

### `ClearanceDisabledException`

```csharp
ClearanceDisabledException(string message, string detailsJson = "{}")
```
