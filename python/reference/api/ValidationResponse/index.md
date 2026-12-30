[All types](https://docs.fatoority.com/python/reference/api/)

# ValidationResponse

Source: https://docs.fatoority.com/python/reference/api/ValidationResponse/

ZATCA's answer to a compliance, reporting or clearance request.

## Create

### `decode_response`

```python
decode_response(
    operation: InvoiceOperation,
    response: HttpResponse
) -> ValidationResponse
```

Decode the response to `operation`, for example one stored before a restart:

```python
response = HttpResponse(status, headers, body, is_complete=is_complete, exceeded_limit=limit)
result = ValidationResponse.decode_response(operation, response)
```

The result is the same as from the client. A status or operation inside the body is ignored. An incomplete response is never accepted and never a duplicate. Raises `NetworkError` if the body matters and is not complete. For other statuses, such as HTTP 503, the error is that of the status.

## Properties

| Property |
| --- |
| `http_status: Optional[int]` |
| `outcome: InvoiceOutcome` |
| `should_resend_to_confirm: bool` Whether ZATCA may have the reported or cleared invoice, and sending the same signed XML again is the way to find out: the `outcome` is unknown. If the second answer is the same, look into it yourself. ZATCA only recognises a duplicate for 24 hours. It is `False` for a compliance check, which neither reports nor clears the invoice. The library never sends anything again on its own. For a request without a response, see `FatooraError.should_resend_to_confirm`. |
| `cleared_invoice_base64: Optional[str]` |
| `cleared_invoice_xml: Optional[str]` The decoded cleared invoice, or null when the response has none. Fails when the content is not base64-encoded UTF-8 text without NUL, or when the body of a duplicate cannot be read. |
| `reporting_status: Optional[ReportingStatus]` The parsed `reportingStatus`, or null when the response has none. |
| `clearance_status: Optional[ClearanceStatus]` The parsed `clearanceStatus`, or null when the response has none. |
| `qr_seller_status: Optional[str]` |
| `qr_buyer_status: Optional[str]` |
| `validation_results: ValidationResults` |

## Methods

### `close`

```python
close() -> None
```

Release the native object. Safe to call twice; `with` calls it for you.

### `ensure_accepted`

```python
ensure_accepted() -> None
```

### `match_cleared_invoice`

```python
match_cleared_invoice(submitted: SignedInvoice) -> Optional[ClearedInvoice]
```

Get the cleared invoice, after checking that ZATCA accepted it and that it is the `submitted` one.

`None` means that ZATCA accepted the invoice and did not return it. Look for the cleared invoice in an earlier response, and do not give the buyer the XML that you submitted.

The invoice must have the same UUID and invoice hash, a new signature, and a QR code that belongs to both. A duplicate works too.

Raises `ApiError` unless ZATCA accepted the invoice. Any other error has the details type `api_cleared_invoice`, and does not mean that ZATCA rejected the invoice.
