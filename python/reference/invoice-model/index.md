# Invoice model

Source: https://docs.fatoority.com/python/reference/invoice-model/

A builder takes your invoice data and calculates the VAT and totals. For a first
invoice, follow [the guide](https://docs.fatoority.com/python/guides/invoice-creation/).

Building checks formats and amounts. It does not run ZATCA's business rules; use
[validation](https://docs.fatoority.com/python/reference/invoice-validation/) for those.

## Required fields

| Field | Set with | Expected value |
| --- | --- | --- |
| Type and subtype | The constructor | Tax invoice, prepayment, credit note or debit note; standard or simplified. Credit and debit notes also need the original invoice and a reason. |
| ID | `InvoiceBuilder.set_id` | Your invoice number, such as `INV-1001`. Not blank. |
| UUID | `InvoiceBuilder.set_uuid` | A new UUID for each invoice. Only checked for blank text. |
| Issue time | `InvoiceBuilder.set_issue_datetime` | A `datetime` with a time zone, or text in Riyadh time such as `2026-10-15T12:30:00`. See [time of issue](https://docs.fatoority.com/python/reference/invoice-model/#issue-time). |
| Currency | `InvoiceBuilder.set_currency` | An ISO code, such as `SAR`. |
| Previous invoice hash | `InvoiceBuilder.set_previous_invoice_hash` | The [invoice hash](https://docs.fatoority.com/python/reference/invoice-hash/) of this device's previous invoice, not a checksum of its file. The builder does not check the chain; a [chain position](https://docs.fatoority.com/python/reference/invoice-model/#chain-position) sets this and the counter together. |
| Invoice counter | `InvoiceBuilder.set_invoice_counter` | A whole number that goes up by one per invoice. |
| Seller | `InvoiceBuilder.set_seller` | Name, address and VAT number. Another ID, such as a CRN, is optional. |
| Payment means | `InvoiceBuilder.add_payment_means` | A payment code, such as `10` for cash. The code list is not checked. |
| Items | `InvoiceBuilder.add_line_item` | At least one, with a description, quantity, unit price before VAT, VAT rate and VAT category: standard, zero-rated, exempt or out of scope. |

A VAT rate is a percentage from 0 to 100 with at most two decimal places. Only the
standard category can have a rate above zero. Quantities and prices cannot be
negative, on credit notes either.

An invoice has no VAT category of its own. After you build or read one, its totals have the taxable
amount and the VAT [for each category and rate](https://docs.fatoority.com/python/guides/invoice-recipes/#vat-breakdown).

An address needs a country (`SA` or `SAU`), city, street, building number and postal
code. It can also have an additional street, additional number and district. If you do not have
a part, such as a building number, pass empty text: the invoice builds, and
[validation](https://docs.fatoority.com/python/reference/invoice-validation/) tells you what ZATCA expects. A VAT number is only checked for
blank text here; validation checks its format.

Text cannot have a character that XML does not allow, such as the separator U+001D that a barcode scanner can send. Building then fails and names
[the field](https://docs.fatoority.com/python/reference/errors/#details).

## Time of issue

An invoice states its date and time of issue in Riyadh time, such as `00:30:00`, or in UTC,
such as `21:30:00Z`. **Use Riyadh time.** Between 00:00 and 03:00 in Riyadh, the date in UTC is the
day before. A sale at 00:30 on 1 March would then have the date 28 February, which can put it into
the wrong VAT period.

A time value is written in Riyadh time, whatever its time zone, and a fraction of a second is
dropped, not rounded.
Text without a zone, such as `2026-03-01T00:30:00`, is Riyadh time. Text with a `Z`, such as
`2026-02-28T21:30:00Z`, stays in UTC. Text can also end with the offset of Riyadh, `+03:00`. Another
offset or a fraction in text is an error.

`issue_datetime` on the invoice is a `datetime` with the offset that the invoice uses: `+03:00` for
Riyadh time, or UTC. So its date is the date on the invoice. Another invoice that you give this value is in
Riyadh time, also if the first one is in UTC, as every invoice from 0.8 is. To keep its date and time, pass
the text `f"{invoice.issue_date}T{invoice.issue_time}"`.

## Chain position

**New in 0.9** Each device numbers its invoices from 1, and every invoice has the
[hash of the one before](https://docs.fatoority.com/python/concepts/e-invoicing/#invoices-form-a-chain). `ChainPosition` works
out both values, so you do not add up counters or look up the fixed hash of the first invoice:

```python
if last_invoice is None:
    position = ChainPosition.first()
else:
    position = ChainPosition.after(last_invoice.counter, last_invoice.hash)
builder.set_chain_position(position)  # Or InvoiceBuilder(..., chain_position=position)
```

| To | Use |
| --- | --- |
| Follow a signed invoice you still have | `ChainPosition.after_invoice(signed)` |
| Read the two values | `invoice_counter`, `previous_invoice_hash` |
| Make sure that a finished invoice has them | `signed.ensure_chain_position(position)`. An unsigned `FinalizedInvoice` has the same method |

**You store the last invoice.** The position is only a calculation: it saves nothing and locks nothing.
Lock the device's last counter and hash while you issue an invoice, and save the new ones
[in the same transaction](https://docs.fatoority.com/python/guides/go-live/#3-keep-the-invoice-chain-safe). Pass the last invoice
you issued, whatever its type, and even if ZATCA rejected it.

**After a renewal, you decide where the chain goes on.** ZATCA's sources disagree on whether the
counter restarts at 1 with new production credentials, so [ask ZATCA](https://docs.fatoority.com/python/guides/renewal/#chain-after-renewal)
before you renew.

These are [validation errors](https://docs.fatoority.com/python/reference/errors/#details). `field` and `kind` say what is wrong:

| `field` | `kind` | Reason |
| --- | --- | --- |
| `invoice_counter` | `out_of_range` | The last counter is 0, or so large that no number follows it |
| `previous_invoice_hash` | `invalid_format` | The last hash is not the Base64 of a 32-byte SHA-256 digest. Hexadecimal text and the fixed hash of the first invoice are refused too. |
| `invoice_counter`, `previous_invoice_hash` | `mismatch` | The invoice has another value, or you also set the field on the builder to another value |

Setting the counter and the hash separately still works, and does none of these checks.

## Optional fields

Methods that start with `set` replace the earlier value. Methods that start with
`add` add one more entry.

| Field | Set with | Expected value |
| --- | --- | --- |
| Buyer | `InvoiceBuilder.set_buyer` | Name, address and IDs. Needed for standard invoices; validation checks which IDs. |
| More seller or buyer IDs | `Party(..., identifiers=(...))` | `Identifier` values: a value and its scheme, such as `CRN`. |
| Note | `InvoiceBuilder.add_note` | Text with an optional language. |
| Discount on the invoice | `InvoiceBuilder.add_allowance` | An amount or percentage, with its own VAT category and rate. |
| Charge on the invoice | `InvoiceBuilder.add_charge` | The same, for delivery fees and other surcharges. |
| Exemption reason | `InvoiceBuilder.add_tax_exemption` | Reason code and text for a zero-rated, exempt or out-of-scope group. |
| Prepaid amount | `InvoiceBuilder.set_prepaid_amount` | Subtracted from the amount to pay. Added up from the [prepayment lines](https://docs.fatoority.com/python/guides/invoice-recipes/#deduct-a-prepayment) if you leave it out. |
| Payable rounding | `InvoiceBuilder.set_payable_rounding_amount` | Can be negative. |
| Billing reference | `InvoiceBuilder.add_billing_reference` | Another invoice this one refers to. |
| Purchase order, contract | `InvoiceBuilder.set_purchase_order_id`, `InvoiceBuilder.set_contract_id` | Their IDs. |
| Delivery dates | `InvoiceBuilder.set_delivery` | The actual and the latest date. |
| VAT in another currency | `InvoiceBuilder.set_tax_currency` | A currency and the VAT amount in it. |
| VAT per category | `InvoiceBuilder.add_vat_breakdown` | Only when you must supply the totals yourself. They are checked. |
| Flags | `InvoiceBuilder.set_flags` | Third party, nominal, export, summary and self-billed. |

`None` means "not given". An empty string is still a value. The IDs of the invoice, a line, an order, a contract, a referenced invoice, a party or an item must not be blank, and lose the spaces around them. The name of the seller must not be blank either.

## Build an item in steps

`InvoiceBuilder.add_line_item` covers an item with a quantity and a price. For more, use
`LineItemBuilder` and add the result with `InvoiceBuilder.add_item`.

| To | Use |
| --- | --- |
| Name the item | `LineItemBuilder.set_item_name` |
| Set the quantity and unit | `LineItemBuilder.set_invoiced_quantity`, `LineItemBuilder.set_invoiced_quantity_unit_code` |
| Set the price before VAT | `LineItemBuilder.set_item_net_price` |
| Price a pack of several units | `LineItemBuilder.set_item_price_base_quantity` |
| Show a price before discount | `LineItemBuilder.set_item_gross_price`, `LineItemBuilder.set_item_price_discount` |
| Discount or charge the line | `LineItemBuilder.add_allowance`, `LineItemBuilder.add_charge` |
| Set the VAT | `LineItemBuilder.set_vat_category`, `LineItemBuilder.set_vat_rate`, `LineItemBuilder.set_exemption` |
| Add your own, the buyer's or a standard item ID | `LineItemBuilder.set_item_seller_identifier`, `LineItemBuilder.set_item_buyer_identifier`, `LineItemBuilder.set_item_standard_identifier` |
| Refer to another document, or state VAT subtotals of the line | `LineItemBuilder.add_document_reference`, `LineItemBuilder.add_tax_subtotal` |
| Supply line amounts yourself | `LineItemBuilder.set_line_net_amount`, `LineItemBuilder.set_line_vat_amount`, `LineItemBuilder.set_line_amount_with_vat` |

A line for an advance payment has [a constructor of its own](https://docs.fatoority.com/python/guides/invoice-recipes/#deduct-a-prepayment).

### The amounts of a line

Two notebooks for SAR 60 each, with SAR 10 off each and 15% VAT:

| Amount | Example | Set with |
| --- | --- | --- |
| Unit price before the discount | 60 | `LineItemBuilder.set_item_gross_price` |
| Discount per unit | 10 | `LineItemBuilder.set_item_price_discount` |
| Unit price | 60 − 10 = 50 | `LineItemBuilder.set_item_net_price` |
| Line total without VAT (net) | 2 × 50 = 100 | `LineItemBuilder.set_line_net_amount` |
| Line VAT | 100 × 15% = 15 | `LineItemBuilder.set_line_vat_amount` |
| Line total with VAT | 100 + 15 = 115 | `LineItemBuilder.set_line_amount_with_vat` |

Set the first two, or only the unit price. The rest is calculated. All prices are without VAT.
A discount on the whole line, with `LineItemBuilder.add_allowance`, lowers the line total and
not the unit price.

If you supply a line total yourself, it is [checked against the calculation](https://docs.fatoority.com/python/reference/numbers/#calculated-and-supplied-values).
A line VAT that you supply is kept and not compared, but it must be zero in a category other than standard.
[The recipes](https://docs.fatoority.com/python/guides/invoice-recipes/) show more lines.

A line item gives its amount with VAT (KSA-12) as `gross_amount`, next to the
amount without VAT and the VAT amount, for example to show lines with VAT on a receipt. It is the value in
the XML: the two amounts added. It is `None` if the line leaves the amount out of the XML. Only a line that you read from an invoice has it: it is no argument of `InvoiceLineItem`.

## Types and signatures

Building uses up the builder, even when it fails, and signing uses up the unsigned invoice.
Using either again fails.

### Create an invoice

Import from `fatoora`. Enum values are `InvoiceTypeKind.TAX`, `PREPAYMENT`, `CREDIT_NOTE`, `DEBIT_NOTE`; `InvoiceSubType.STANDARD` / `SIMPLIFIED`; and `VatCategory.EXEMPT`, `STANDARD`, `ZERO`, `OUT_OF_SCOPE`. Decimal inputs accept `decimal.Decimal`, a decimal string, or an integer; binary floats are rejected. Timestamps accept a timezone-aware `datetime` or text; see [time of issue](https://docs.fatoority.com/python/reference/invoice-model/#issue-time); dates accept `datetime.date` or `"YYYY-MM-DD"`; UUIDs accept `uuid.UUID` or text.

```python
InvoiceBuilder(
    invoice_type: InvoiceTypeKind, invoice_subtype: InvoiceSubType, *,
    id: str | None = None, uuid: UUID | str | None = None,
    issue_datetime: datetime | str | None = None, currency: str | None = None,
    previous_invoice_hash: str | None = None, invoice_counter: int | None = None,
    flags: int | InvoiceFlag | None = None,
    original_invoice: OriginalInvoiceRef | None = None,
    original_invoice_reason: str | None = None,
    seller: Party | None = None, buyer: Party | None = None,
    chain_position: ChainPosition | None = None,
)
```

Pass the header fields as keyword arguments, call the setters, or mix both. Every setter returns the builder, so calls chain: `InvoiceBuilder(...).set_seller(...).add_line_item(...).build()`.

| Call | Notes |
| --- | --- |
| `set_id(invoice_id: str)` | |
| `set_uuid(uuid: UUID | str)` | |
| `set_issue_datetime(issue_datetime: datetime | str)` | Naive `datetime` raises `ValueError`. |
| `set_currency(currency_code: str)` | |
| `set_previous_invoice_hash(previous_invoice_hash: str)` | |
| `set_invoice_counter(invoice_counter: int)` | |
| `set_chain_position(chain_position: ChainPosition)` | [Both of them](https://docs.fatoority.com/python/reference/invoice-model/#chain-position) |
| `set_flags(flags: int | InvoiceFlag)` | |
| `set_seller(party: Party)` | The seller needs an address and a VAT ID. The first of `party.identifiers` is the other ID; the rest are additional identifiers. |
| `set_seller(name: str, *, vat_id: str, address: Address | None = None, country_code=..., city=..., street=..., building_number=..., postal_code=..., additional_street=None, additional_number=None, district=None, province=None, other_id=None, other_id_scheme=None)` | Pass `address=Address(...)` or the address fields, not both. |
| `set_buyer(party: Party)` | The buyer's address and VAT ID are optional. |
| `set_buyer(name: str, *, address: Address | None = None, vat_id=None, other_id=None, other_id_scheme=None, ...address fields...)` | As `set_seller`; `vat_id` is optional. |
| `set_buyer_without_address(name: str, vat_id=None, other_id=None, scheme=None)` | |
| `add_line_item(description: str, quantity, unit_code: str, unit_price, vat_rate, vat_category: VatCategory, *, id=None, exemption=TaxExemption(), document_references=(), tax_subtotals=())` | `document_references` holds `OriginalInvoiceRef` values. |
| `add_item(item: InvoiceLineItem)` | `total_amount` and `vat_amount` are calculated when `None`. A given `total_amount` must be within 0.01 of the calculation; a given `vat_amount` is kept and not compared, but must be zero in a category other than standard. |
| `add_note(text: str, *, language: str | None = None)` | Appends a note. |
| `add_payment_means(value: PaymentMeans)` | Appends a payment means. |
| `add_allowance(value: Adjustment, category: VatCategory | None = None, rate=None, exemption=None)` | Document-level allowance (discount). Omitted arguments come from the `Adjustment`. |
| `add_charge(value: Adjustment, category: VatCategory | None = None, rate=None, exemption=None)` | Document-level charge. |
| `add_adjustment(value: Adjustment)` | Allowance or charge described entirely by the value (`charge`, `category`, `rate`, tax category count, omitted rate), such as one read from `invoice.adjustments`. |
| `add_tax_exemption(category: VatCategory, rate, exemption: TaxExemption)` | |
| `set_delivery(actual: date | str | None = None, latest: date | str | None = None)` | |
| `build()` | Returns `FinalizedInvoice`. |

A setter that rejects a value leaves the builder usable, so you can correct it. Close owned objects with `close()` or use a `with` block; closing a consumed builder is safe.

### Read invoice data

`FinalizedInvoice` and `SignedInvoice` expose the invoice data as read-only properties:

| Property | Value |
| --- | --- |
| `id`, `currency`, `previous_invoice_hash`, `payment_means_code` | `str` |
| `uuid` | `str` (the exact text) |
| `issue_datetime` | timezone-aware `datetime`, in Riyadh time or UTC as on the invoice |
| `issue_date` | `date` |
| `issue_time` | `str`, `HH:MM:SS` (AST) or `HH:MM:SSZ` (UTC) as written |
| `invoice_counter`, `line_item_count`, `flags_raw` | `int` |
| `invoice_type_kind` / `invoice_sub_type` | `InvoiceTypeKind` / `InvoiceSubType` |
| `seller` / `buyer` | `Party` / `Optional[Party]` |
| `notes`, `payment_means`, `billing_references` | lists of `InvoiceNote`, `PaymentMeans`, `OriginalInvoiceRef` |
| `original_invoice_ref` / `original_invoice_reason` | `Optional[OriginalInvoiceRef]` / `Optional[str]` |
| `purchase_order_id`, `contract_id`, `payment_instruction`, `allowance_reason` | `Optional[str]` |
| `tax_currency` / `tax_currency_amount` | `Optional[str]` / `Optional[Decimal]` |
| `invoice_level_charge`, `invoice_level_discount` | `Decimal` |
| `actual_delivery_date` / `latest_delivery_date` | `Optional[date]` |
| `line_items` | `list[InvoiceLineItem]` |
| `adjustments` / `vat_breakdown` | `list[Adjustment]` / `list[VatBreakdown]` |
| `totals` | `InvoiceTotals`: `line_extension`, `allowance_total`, `charge_total`, `taxable_amount`, `tax_amount`, `tax_inclusive`, `prepaid_amount`, `payable_rounding_amount` and `payable_amount`, all `Decimal` |
| `flags` | `set[InvoiceFlag]` |
| `xml` | `str` |

Methods: `line_item(index: int) -> InvoiceLineItem`, `compute_invoice_hash() -> str` (calculates the [invoice hash](https://docs.fatoority.com/python/reference/invoice-hash/)), and the queries `is_third_party()`, `is_nominal()`, `is_export()`, `is_summary()`, `is_self_billed()` and `is_simplified()`.

### Value models

Everything read from an invoice is a frozen dataclass: compare values with `==`, copy them with `dataclasses.replace`, and pass them back to the builder. They need no `close()`. Optional fields are `None` when absent.

| Model | Fields |
| --- | --- |
| `Party(name, address=None, vat_id=None, identifiers=())` | `vat_id` and `identifiers` hold `Identifier` values (strings are accepted as input); `other_id` is the first identifier. |
| `Identifier(value, scheme=None)` | An identifier and its `schemeID`, such as `Identifier("7003339333", "CRN")`. |
| `Address(country_code, city, street, building_number, postal_code, additional_street=None, additional_number=None, district=None, province=None)` | Validated on construction; the country code becomes ISO alpha-3 (`"SA"` reads back as `"SAU"`). |
| `InvoiceNote(text, language_id=None)` | `language` is `language_id` or `"en"`. |
| `OriginalInvoiceRef(id, uuid=None, issue_date=None, issue_time=None, document_type_code=None)` | Billing references and line document references. `issue_date` is a `date`. |
| `PaymentMeans(code, instruction_notes=(), account_identifier=None, payment_terms=None)` | `with_instruction_note(note)` and `with_account(id, terms)` return copies. |
| `Adjustment(amount, reason=None, reason_code=None, base_amount=None, percentage=None, charge=False, category=None, rate=None, exemption=TaxExemption(), tax_category_count=1, omitted_rate=False)` | `Adjustment.percent_of(base, percent, **fields)` calculates `amount`. Line adjustments read back with their line's category and rate. |
| `InvoiceLineItem(description, unit_code, quantity, unit_price, total_amount=None, vat_rate, vat_amount=None, vat_category, ...)` | `vat_rate` and `vat_category` are required. Pass the amounts and the rate by keyword: a VAT rate and a VAT amount in the wrong order are not noticed. For an advance payment, use `InvoiceLineItem.prepayment(description, reference, *paid)`. |

`FinalizedInvoice.sign(signer: InvoiceSigner) -> SignedInvoice` signs. You can use the signer again. See [signing](https://docs.fatoority.com/python/reference/invoice-signing/) for metadata and [XML](https://docs.fatoority.com/python/reference/xml/) for serialization.

## What an invoice contains

| Part | Contents |
| --- | --- |
| Data | Everything you set: identity, type, parties, notes, references, flags, items and adjustments. |
| Item | Description, quantity, unit, unit price, total, VAT rate, VAT amount and category. Positions start at zero. |
| Totals | Sum of lines, allowances, charges, taxable amount, VAT, total with VAT, prepaid amount, rounding, and amount to pay. |
| Hash | The [invoice hash](https://docs.fatoority.com/python/reference/invoice-hash/). The next invoice carries it as its previous hash. |

A signed invoice also has the [signature details and QR code](https://docs.fatoority.com/python/reference/invoice-signing/).
Reading an invoice from [XML](https://docs.fatoority.com/python/reference/xml/) gives you the same data.
