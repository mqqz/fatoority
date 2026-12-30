[All types](https://docs.fatoority.com/javascript/reference/api/)

# ClearanceDisabledError

Source: https://docs.fatoority.com/javascript/reference/api/ClearanceDisabledError/

ZATCA answered a clearance request with HTTP 303 and its message that clearance is disabled.

The invoice is neither cleared nor reported. Pass the same signed invoice to `ZatcaClient.reportStandardInvoice`; the client never does that on its own. Any other HTTP 303 is an `ApiError`. Only the English message is recognised, so do not ask for Arabic messages when you clear. A browser hides HTTP 303, so there you get a `NetworkError` instead.

```ts
class ClearanceDisabledError extends ApiError
```
