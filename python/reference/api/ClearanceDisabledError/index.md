[All types](https://docs.fatoority.com/python/reference/api/)

# ClearanceDisabledError

Source: https://docs.fatoority.com/python/reference/api/ClearanceDisabledError/

ZATCA answered a clearance request with HTTP 303 and its message that clearance is disabled (code 10).

The invoice is neither cleared nor reported. Pass the same signed invoice to `ZatcaClient.report_standard_invoice`; the client never does that on its own. Any other HTTP 303 is a plain `ApiError`. Only the English message is recognised, so do not ask for Arabic messages when you clear.

```python
class ClearanceDisabledError(ApiError)
```
