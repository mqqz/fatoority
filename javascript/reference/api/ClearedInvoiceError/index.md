[All types](https://docs.fatoority.com/javascript/reference/api/)

# ClearedInvoiceError

Source: https://docs.fatoority.com/javascript/reference/api/ClearedInvoiceError/

The cleared invoice in a response is unreadable or not the submitted one, or its signature could not be verified.

It does not mean that ZATCA rejected the invoice, so do not issue the invoice again. `ClearedInvoice.verifySignature` sends nothing, so its error has no `httpStatus`.

```ts
class ClearedInvoiceError extends ParseError
```

## Properties

| Property | Description |
| --- | --- |
| `reason: 'not_clearance' \| 'unreadable_response' \| 'invalid_base64' \| 'invalid_text' \| 'invalid_xml' \| 'field_mismatch' \| 'invoice_hash_mismatch' \| 'missing_signature' \| 'invalid_signature' \| 'unsupported_signature' \| 'missing_qr_code' \| 'invalid_qr_code'` | What is wrong. New reasons can appear in any version. |
| `field: string \| null` | The field that differs, such as `'seller'`, if `reason` is `'field_mismatch'`, otherwise `null`. |
