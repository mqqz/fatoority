[All types](https://docs.fatoority.com/java/reference/api/)

# ClearanceDisabledException

Source: https://docs.fatoority.com/java/reference/api/ClearanceDisabledException/

ZATCA answered a clearance request with HTTP 303 and its message that clearance is disabled (code 10).

The invoice is neither cleared nor reported. Pass the same signed invoice to `ZatcaClient.reportStandardInvoice`; the client never does that on its own. Any other HTTP 303 is an `ApiException`. Only the English message is recognised, so do not ask for Arabic messages when you clear.

```java
class ClearanceDisabledException extends ApiException
```

## Constructor

### `ClearanceDisabledException`

```java
new ClearanceDisabledException(String message)
new ClearanceDisabledException(String message, String detailsJson)
```
