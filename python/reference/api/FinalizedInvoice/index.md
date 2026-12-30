[All types](https://docs.fatoority.com/python/reference/api/)

# FinalizedInvoice

Source: https://docs.fatoority.com/python/reference/api/FinalizedInvoice/

A built, unsigned invoice with calculated totals.

## Create

### `from_xml`

```python
from_xml(xml: str) -> FinalizedInvoice
```

Parse unsigned invoice XML.

### `from_file`

```python
from_file(path: _StrPath) -> FinalizedInvoice
```

Read and parse an unsigned invoice XML file.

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

### `begin_signing`

```python
begin_signing(certificate: Certificate) -> PendingInvoiceSignature
```

Prepare the invoice for an external signer (HSM, KMS, ...); the invoice stays usable.

### `begin_signing_at`

```python
begin_signing_at(
    certificate: Certificate,
    signing_time: datetime | str
) -> PendingInvoiceSignature
```

`begin_signing` at a time that you give: see `sign_at`.

### `sign`

```python
sign(signer: InvoiceSigner) -> SignedInvoice
```

### `sign_at`

```python
sign_at(signer: InvoiceSigner, signing_time: datetime | str) -> SignedInvoice
```

`sign` at a time that you give instead of the time of the system clock.

For an application that decides with another clock, such as its database, and for tests. `signing_time` is an aware `datetime` or RFC 3339 text. The certificate must be valid then, and it is the signing time in the invoice, which states it in UTC and whole seconds. It uses up the invoice, like `sign`.
