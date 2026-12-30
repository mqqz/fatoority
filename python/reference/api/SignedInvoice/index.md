[All types](https://docs.fatoority.com/python/reference/api/)

# SignedInvoice

Source: https://docs.fatoority.com/python/reference/api/SignedInvoice/

A signed invoice: the exact signed XML with its hash, signature and QR payload.

## Create

### `from_xml`

```python
from_xml(xml: str) -> SignedInvoice
```

Parse signed invoice XML, checking its local signature, digest and QR integrity.

### `from_file`

```python
from_file(path: _StrPath) -> SignedInvoice
```

Read and parse a signed invoice XML file.

### `from_submission_json`

```python
from_submission_json(json: str) -> SignedInvoice
```

Read a signed invoice from the JSON that `to_submission_json` or the `fatoora invoice-request` command wrote.

The invoice keeps the exact XML and passes the same checks as in `from_xml`. The UUID and the hash in the JSON must be those of the XML. Changes that the invoice hash leaves out, such as other line endings or comments, are not noticed.

## Properties

| Property |
| --- |
| `issue_time: str` `HH:MM:SS` (AST) or `HH:MM:SSZ` (UTC), as written in the invoice. |
| `issue_date: date` |
| `id: str` |
| `uuid: str` The invoice UUID text (core keeps it verbatim; it may not be RFC 4122). |
| `issue_datetime: datetime` Issue time as a timezone-aware `datetime`, on the clock that the invoice states. That is Riyadh time (`+03:00`) or UTC, so the date is the one on the invoice. |
| `currency: str` |
| `previous_invoice_hash: str` |
| `invoice_counter: int` |
| `payment_means_code: str` |
| `vat_category: VatCategory` Deprecated: only the category of the first line. `vat_breakdown` has all of them. |
| `invoice_level_charge: Decimal` |
| `invoice_level_discount: Decimal` |
| `allowance_reason: Optional[str]` |
| `seller: Party` |
| `buyer: Optional[Party]` |
| `note: Optional[InvoiceNote]` The first note, or `None`. |
| `invoice_type_kind: InvoiceTypeKind` |
| `invoice_sub_type: InvoiceSubType` |
| `original_invoice_ref: Optional[OriginalInvoiceRef]` |
| `original_invoice_reason: Optional[str]` |
| `actual_delivery_date: Optional[date]` |
| `latest_delivery_date: Optional[date]` |
| `payment_instruction: Optional[str]` |
| `tax_currency: Optional[str]` |
| `tax_currency_amount: Optional[Decimal]` |
| `notes: list[InvoiceNote]` |
| `billing_references: list[OriginalInvoiceRef]` |
| `payment_means: list[PaymentMeans]` |
| `purchase_order_id: Optional[str]` |
| `contract_id: Optional[str]` |
| `adjustments: list[Adjustment]` Document-level allowances and charges. |
| `vat_breakdown: list[VatBreakdown]` |
| `line_item_count: int` |
| `line_items: list[InvoiceLineItem]` |
| `totals: InvoiceTotals` |
| `flags_raw: int` |
| `flags: set[InvoiceFlag]` |
| `xml: str` The invoice XML. |
| `qr_code: str` |
| `invoice_hash: str` The base64 invoice hash stored in the signed XML. The next invoice needs it as its `previous_invoice_hash`. Signing and `from_xml` fail unless it matches the content. ZATCA's clearance does not change it. |
| `signature: str` |
| `public_key: str` The public key of the signing certificate as Base64 DER text, not a `PublicKey`. |
| `zatca_key_signature: Optional[str]` Base64 signature value of the signing certificate, or null when absent. |
| `cert_hash: str` |
| `signed_props_hash: str` |
| `signing_time: datetime` Signing time as a timezone-aware (UTC) `datetime`. |
| `issuer: str` |
| `serial: str` |

## Methods

### `close`

```python
close()
```

### `line_item`

```python
line_item(index: int) -> InvoiceLineItem
```

### `is_third_party`

```python
is_third_party() -> bool
```

### `is_nominal`

```python
is_nominal() -> bool
```

### `is_export`

```python
is_export() -> bool
```

### `is_summary`

```python
is_summary() -> bool
```

### `is_self_billed`

```python
is_self_billed() -> bool
```

### `is_simplified`

```python
is_simplified() -> bool
```

### `compute_invoice_hash`

```python
compute_invoice_hash() -> str
```

Calculate the base64 invoice hash of this invoice's XML.

Signing does not change it, and a signed invoice already stores it as `invoice_hash`. For an unsigned invoice read from XML, this is the hash of `xml`, which can differ from the hash of the source text.

### `hash`

```python
hash() -> str
```

Deprecated: renamed to `compute_invoice_hash`.

### `ensure_chain_position`

```python
ensure_chain_position(position: ChainPosition) -> None
```

Raise `ValidationError` unless the invoice has the position's counter and previous hash.

The error has an issue for each value that differs. Nothing else about the invoice is checked.

### `to_xml_base64`

```python
to_xml_base64() -> str
```

### `to_submission_json`

```python
to_submission_json() -> str
```

The JSON body that ZATCA receives when the invoice is reported, cleared or checked for compliance: the invoice hash, the UUID and the exact signed XML in base64.

It has no credentials, but it does contain the whole invoice, so do not log it. The order of the fields and the spacing may change between versions of this library.

### `validate_for_issuance`

```python
validate_for_issuance(
    position: ChainPosition,
    *,
    evaluated_at: Optional[datetime | str]=None
) -> LocallyValidatedInvoice
```

Check the invoice strictly, as the last step before you issue and send it.

Runs every stage of the local ZATCA profile that applies, and checks that the invoice has the counter and previous hash of `position`, and that the signing certificate has the VAT number of the seller (the buyer, if self-billed), permits this type of invoice and is within its validity period. A certificate that states no VAT number or no invoice types gives a warning.

`evaluated_at` is the time for the time-dependent rules and the certificate: an aware `datetime` or RFC 3339 text, now by default.

Raises `IssuanceValidationError` if a check finds an error, with every finding in `findings`. Its `report` has the same shape as the one of the result, so you can store either as the record of the run. Success does not mean that ZATCA accepts the invoice.
