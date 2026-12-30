[All types](https://docs.fatoority.com/csharp/reference/api/)

# InvoiceOperation

Source: https://docs.fatoority.com/csharp/reference/api/InvoiceOperation/

Which invoice request a stored response answers.

## Values

| Value | Meaning |
| --- | --- |
| `InvoiceOperation.Reporting = 0` |  |
| `InvoiceOperation.Clearance = 1` |  |
| `InvoiceOperation.Compliance = 2` |  |
| `InvoiceOperation.StandardReporting = 3` | Reporting of a standard invoice while ZATCA has disabled clearance. Unlike for a simplified invoice, HTTP 409 is an error. |
