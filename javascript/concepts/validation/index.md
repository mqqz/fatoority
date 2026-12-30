# What local validation proves

Source: https://docs.fatoority.com/javascript/concepts/validation/

Local validation runs on your machine, without a network connection. It finds
most mistakes before ZATCA sees them. ZATCA still has the final word.

| Checked locally | Only ZATCA can tell |
| --- | --- |
| The XML follows the UBL 2.1 schema | Whether your certificate is trusted and not revoked |
| All 257 business rules of ZATCA's SDK `238-R3.4.8` | Whether the seller is registered |
| The signature matches the XML and the certificate | Whether the invoice is a duplicate |
| The QR code agrees with the invoice | Whether the invoice is accepted |
| The previous invoice hash is the one you supply | |

## Good to know

- Building and signing do not run these checks. Validate explicitly.
- The chain check needs the previous invoice's hash from **your** records. Without
  it the report is incomplete, and an incomplete report is never valid.
- For standard invoices the ZATCA check skips the signature and the QR code, because ZATCA
  adds its stamp during clearance.
- Warnings do not make an invoice invalid. Keep them and look at them.
- The rules are the same in every environment.

## Which step proves what

| You have | What you know |
| --- | --- |
| A built invoice | The required fields are there, and the amounts add up |
| A signed invoice | Also, its hash, signature and QR code match its content |
| A valid report | The XML passes the schema, the business rules and the other checks above |
| An invoice that passed the [strict check](https://docs.fatoority.com/javascript/reference/invoice-validation/#issuance) | All of this for one signed invoice. It also has the counter and previous hash that you expect, and its certificate fits the seller, the type of invoice and the date. |
| A response with the outcome **Accepted** | ZATCA reported or cleared the invoice |

Only the last one is ZATCA's decision.

See [validate an invoice](https://docs.fatoority.com/javascript/guides/validation/) for the code, and the
[comparison with ZATCA's SDK](https://docs.fatoority.com/development/sdk-parity/) for how this is tested.
