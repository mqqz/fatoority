# Invoice model

Source: https://docs.fatoority.com/rust/reference/invoice-model/

A builder takes your invoice data and calculates the VAT and totals. For a first
invoice, follow [the guide](https://docs.fatoority.com/rust/guides/invoice-creation/).

Building checks formats and amounts. It does not run ZATCA's business rules; use
[validation](https://docs.fatoority.com/rust/reference/invoice-validation/) for those.

## Required fields

| Field | Set with | Expected value |
| --- | --- | --- |
| Type and subtype | The constructor | Tax invoice, prepayment, credit note or debit note; standard or simplified. Credit and debit notes also need the original invoice and a reason. |
| ID | `InvoiceBuilder::id` | Your invoice number, such as `INV-1001`. Not blank. |
| UUID | `InvoiceBuilder::uuid` | A new UUID for each invoice. |
| Issue time | `InvoiceBuilder::issue_datetime` | A `Timestamp`, as `Timestamp::now().into()`, or text in Riyadh time such as `2026-10-15T12:30:00`. See [time of issue](https://docs.fatoority.com/rust/reference/invoice-model/#issue-time). |
| Currency | `InvoiceBuilder::currency` | An ISO code, such as `SAR`. |
| Previous invoice hash | `InvoiceBuilder::previous_invoice_hash` | The [invoice hash](https://docs.fatoority.com/rust/reference/invoice-hash/) of this device's previous invoice, not a checksum of its file. The builder does not check the chain; a [chain position](https://docs.fatoority.com/rust/reference/invoice-model/#chain-position) sets this and the counter together. |
| Invoice counter | `InvoiceBuilder::invoice_counter` | A whole number that goes up by one per invoice. |
| Seller | `InvoiceBuilder::seller` | Name, address and VAT number. Another ID, such as a CRN, is optional. |
| Payment means | `InvoiceBuilder::payment_means` | A payment code, such as `10` for cash. The code list is not checked. |
| Items | `InvoiceBuilder::line_item` | At least one, with a description, quantity, unit price before VAT, VAT rate and VAT category: standard, zero-rated, exempt or out of scope. |

A VAT rate is a percentage from 0 to 100 with at most two decimal places. Only the
standard category can have a rate above zero. Quantities and prices cannot be
negative, on credit notes either.

An invoice has no VAT category of its own. After you build or read one, its totals have the taxable
amount and the VAT [for each category and rate](https://docs.fatoority.com/rust/guides/invoice-recipes/#vat-breakdown).

An address needs a country (`SA` or `SAU`), city, street, building number and postal
code. It can also have an additional street, additional number and district. If you do not have
a part, such as a building number, pass empty text: the invoice builds, and
[validation](https://docs.fatoority.com/rust/reference/invoice-validation/) tells you what ZATCA expects. A VAT number is only checked for
blank text here; validation checks its format.

Text cannot have a character that XML does not allow, such as the separator U+001D that a barcode scanner can send. Building then fails and names
[the field](https://docs.fatoority.com/rust/reference/errors/#details).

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

`issue_datetime()` on the invoice data returns the same `IssueTimestamp`. A clone of it gives another
invoice the same date and time. Its `timestamp()` is the moment without the clock, and as text it has the
offset, as in `2026-03-01T00:30:00+03:00`. For a time of `chrono`, `time` or `jiff`, see
[dates and times](https://docs.fatoority.com/rust/reference/package/#dates-and-times).

## Chain position

**New in 0.9** Each device numbers its invoices from 1, and every invoice has the
[hash of the one before](https://docs.fatoority.com/rust/concepts/e-invoicing/#invoices-form-a-chain). `ChainPosition` works
out both values, so you do not add up counters or look up the fixed hash of the first invoice:

```rust
let position = match last_invoice {
    None => ChainPosition::first(),
    Some((counter, hash)) => ChainPosition::after(counter, hash.parse()?)?,
};
let builder = builder.chain_position(position);
```

| To | Use |
| --- | --- |
| Follow a signed invoice you still have | `ChainPosition::after_invoice(&signed)` |
| Read the two values | `invoice_counter()`, `previous_invoice_hash()` |
| Make sure that a finished invoice has them | `signed.ensure_chain_position(&position)`. An unsigned `FinalizedInvoice` has the same method |

**You store the last invoice.** The position is only a calculation: it saves nothing and locks nothing.
Lock the device's last counter and hash while you issue an invoice, and save the new ones
[in the same transaction](https://docs.fatoority.com/rust/guides/go-live/#3-keep-the-invoice-chain-safe). Pass the last invoice
you issued, whatever its type, and even if ZATCA rejected it.

**After a renewal, you decide where the chain goes on.** ZATCA's sources disagree on whether the
counter restarts at 1 with new production credentials, so [ask ZATCA](https://docs.fatoority.com/rust/guides/renewal/#chain-after-renewal)
before you renew.

These are [validation errors](https://docs.fatoority.com/rust/reference/errors/#details). `field` and `kind` say what is wrong:

| `field` | `kind` | Reason |
| --- | --- | --- |
| `invoice_counter` | `out_of_range` | The last counter is 0, or so large that no number follows it |
| `previous_invoice_hash` | `invalid_format` | The last hash is not the Base64 of a 32-byte SHA-256 digest. Hexadecimal text and the fixed hash of the first invoice are refused too. |
| `invoice_counter`, `previous_invoice_hash` | `mismatch` | The invoice has another value, or you also set the field on the builder to another value |

Setting the counter and the hash separately still works, and does none of these checks.

## Optional fields

Methods named after a list, such as `note` or `allowance`, add an entry each time.
The others replace the earlier value.

| Field | Set with | Expected value |
| --- | --- | --- |
| Buyer | `InvoiceBuilder::buyer` | Name, address and IDs. Needed for standard invoices; validation checks which IDs. |
| More seller or buyer IDs | `Party::identifier`, on the party before you set it | A value and its scheme, such as `CRN`. |
| Note | `InvoiceBuilder::note` | Text with an optional language. |
| Discount on the invoice | `InvoiceBuilder::allowance` | An amount or percentage, with its own VAT category and rate. |
| Charge on the invoice | `InvoiceBuilder::charge` | The same, for delivery fees and other surcharges. |
| Exemption reason | `InvoiceBuilder::tax_exemption` | Reason code and text for a zero-rated, exempt or out-of-scope group. |
| Prepaid amount | `InvoiceBuilder::prepaid_amount` | Subtracted from the amount to pay. Added up from the [prepayment lines](https://docs.fatoority.com/rust/guides/invoice-recipes/#deduct-a-prepayment) if you leave it out. |
| Payable rounding | `InvoiceBuilder::payable_rounding_amount` | Can be negative. |
| Billing reference | `InvoiceBuilder::billing_reference` | Another invoice this one refers to. |
| Purchase order, contract | `InvoiceBuilder::purchase_order_id`, `InvoiceBuilder::contract_id` | Their IDs. |
| Delivery dates | `InvoiceBuilder::delivery` | The actual and the latest date. |
| VAT in another currency | `InvoiceBuilder::tax_currency` | A currency and the VAT amount in it. |
| VAT per category | `InvoiceBuilder::vat_breakdown` | Only when you must supply the totals yourself. They are checked. |
| Flags | `InvoiceBuilder::flags` | Third party, nominal, export, summary and self-billed. |

`None` means "not given". An empty string is still a value. The IDs of the invoice, a line, an order, a contract, a referenced invoice, a party or an item must not be blank, and lose the spaces around them. The name of the seller must not be blank either.

## Build an item in steps

`InvoiceBuilder::line_item` covers an item with a quantity and a price. For more, use
`LineItemBuilder` and add the result with `InvoiceBuilder::line_item`.
Start one with `LineItem::builder()`.

| To | Use |
| --- | --- |
| Name the item | `LineItemBuilder::item_name` |
| Set the quantity and unit | `LineItemBuilder::invoiced_quantity`, `LineItemBuilder::invoiced_quantity_unit_code` |
| Set the price before VAT | `LineItemBuilder::item_net_price` |
| Price a pack of several units | `LineItemBuilder::item_price_base_quantity` |
| Show a price before discount | `LineItemBuilder::item_gross_price`, `LineItemBuilder::item_price_discount` |
| Discount or charge the line | `LineItemBuilder::allowance`, `LineItemBuilder::charge` |
| Set the VAT | `LineItemBuilder::vat_category`, `LineItemBuilder::vat_rate`, `LineItemBuilder::exemption` |
| Add your own, the buyer's or a standard item ID | `LineItemBuilder::item_seller_identifier`, `LineItemBuilder::item_buyer_identifier`, `LineItemBuilder::item_standard_identifier` |
| Refer to another document, or state VAT subtotals of the line | `LineItemBuilder::document_reference`, `LineItemBuilder::tax_subtotal` |
| Supply line amounts yourself | `LineItemBuilder::line_net_amount`, `LineItemBuilder::line_vat_amount`, `LineItemBuilder::line_amount_with_vat` |

A line for an advance payment has [a constructor of its own](https://docs.fatoority.com/rust/guides/invoice-recipes/#deduct-a-prepayment).

### The amounts of a line

Two notebooks for SAR 60 each, with SAR 10 off each and 15% VAT:

| Amount | Example | Set with |
| --- | --- | --- |
| Unit price before the discount | 60 | `LineItemBuilder::item_gross_price` |
| Discount per unit | 10 | `LineItemBuilder::item_price_discount` |
| Unit price | 60 − 10 = 50 | `LineItemBuilder::item_net_price` |
| Line total without VAT (net) | 2 × 50 = 100 | `LineItemBuilder::line_net_amount` |
| Line VAT | 100 × 15% = 15 | `LineItemBuilder::line_vat_amount` |
| Line total with VAT | 100 + 15 = 115 | `LineItemBuilder::line_amount_with_vat` |

Set the first two, or only the unit price. The rest is calculated. All prices are without VAT.
A discount on the whole line, with `LineItemBuilder::allowance`, lowers the line total and
not the unit price.

If you supply a line total yourself, it is [checked against the calculation](https://docs.fatoority.com/rust/reference/numbers/#calculated-and-supplied-values).
A line VAT that you supply is kept and not compared, but it must be zero in a category other than standard.
[The recipes](https://docs.fatoority.com/rust/guides/invoice-recipes/) show more lines.

A line item gives its amount with VAT (KSA-12) as `gross_amount`, next to the
amount without VAT and the VAT amount, for example to show lines with VAT on a receipt. It is the value in
the XML: the two amounts added. It is `None` if the line leaves the amount out of the XML.
## Types and signatures

Building uses up the builder, even when it fails, and signing uses up the unsigned invoice.
Each takes its object by value.

### Create an invoice

Import from `fatoora_core::invoice`. Start with `InvoiceBuilder::new(invoice_type)`, where the
type is `InvoiceType::Tax(subtype)`, `Prepayment(subtype)`, `CreditNote(subtype)` or
`DebitNote(subtype)` and the subtype is `InvoiceSubType::Standard` or `Simplified`. A credit or
debit note names the original with `.billing_reference(OriginalInvoiceRef::new(id))` and gives
its reason with `.payment_instruction(reason)`.

Every setter takes and returns the builder, so chain the calls or reassign the result.
`build(self)` returns `Result<FinalizedInvoice, InvoiceError>`.

Discounts and charges are `DocumentAdjustment` values: an amount or percentage, a VAT
category and rate, and optionally `with_reason`, `with_reason_code`, `with_exemption`
and `omit_vat_rate()` for out-of-scope entries. `has_vat_rate()` tells you whether a
`LineItem`, `VatBreakdown`, `AllowanceCharge` or `DocumentAdjustment` states a rate.

To copy a discount or charge from another invoice, pass the `AllowanceCharge` from
`data().adjustments()` to `.adjustment(entry)`. It stays a discount or a charge, with
all its values.

`VatCategory` variants are `Standard`, `Zero`, `Exempt`, and `OutOfScope`. Combine `InvoiceFlags::THIRD_PARTY`, `NOMINAL`, `EXPORT`, `SUMMARY`, and `SELF_BILLED` with `|`.

### Values

| Value | Create it with |
| --- | --- |
| `LineItem` | `LineItem::new(description, quantity, unit_code, unit_price, vat_rate, vat_category)?`. For a discount or for amounts of your own, use [`LineItem::builder()`](https://docs.fatoority.com/rust/reference/invoice-model/#build-an-item-in-steps). For an advance payment, use `LineItem::prepayment(description, reference, paid)?`. |
| `Address` | `Address::new(country_code, city, street, building_number, postal_code)`, then `with_additional_street`, `with_additional_number`, `with_district`, `with_province` |
| `Seller` | `Seller::new(name, address, vat_id, other_id)`, with `other_id: Option<OtherId>` |
| `Buyer` | `Buyer::new(name, address, vat_id, other_id)`; everything except the name can be `None` |
| `OtherId` | `OtherId::new(value)` or `OtherId::with_scheme(value, scheme_id)` |
| `Adjustment` | `Adjustment::amount(amount)` or `Adjustment::percent_of(base, percent)`, then `with_reason`, `with_reason_code` |
| `DocumentAdjustment` | `DocumentAdjustment::new(adjustment, category, rate)` |
| `PaymentMeans` | `PaymentMeans::new(code)`, then `with_instruction_note`, `with_payee_financial_account` |
| `OriginalInvoiceRef` | `OriginalInvoiceRef::new(id)`, then `with_uuid`, `with_issue_date`, `with_issue_time`, `with_document_type_code` |
| `InvoiceNote` | `InvoiceNote::new(language, text)` |
| `TaxExemption` | `TaxExemption::default()`, then `with_reason_code`, `with_reason` |
| `Delivery` | `Delivery::default()`, then `with_actual_date`, `with_latest_date` |

Parse the checked text types with `"SAR".parse()?` or `CurrencyCode::parse("SAR")?`:
`CountryCode`, `CurrencyCode`, `IssueTimestamp`, `InvoiceDate`, `InvoiceTime`,
`InvoiceUuid`, `InvoiceHash` and `VatId`. The `uuid` feature adds `From<uuid::Uuid>` for
`InvoiceUuid`. Fields are private and have getters without a `get_` prefix.

### Read invoice data

Both invoice types provide `data() -> &InvoiceData`, `totals() -> &InvoiceTotals`, and `compute_invoice_hash() -> Result<InvoiceHash, SigningError>`. Read fields through the returned data's accessor methods, including `id()`, `uuid() -> &InvoiceUuid`, `issue_date() -> InvoiceDate`, `issue_time() -> InvoiceTime`, `previous_invoice_hash() -> &InvoiceHash`, `seller()`, `buyer()`, `line_items()`, `flags()`, `invoice_type()`, `purchase_order_id()`, `contract_id()`, `payment_instruction()`, `delivery()`, `tax_currency()` and `tax_currency_amount()`. The totals have `line_extension()`, `allowance_total()`, `charge_total()`, `taxable_amount()`, `tax_amount()`, `tax_inclusive_amount()`, `prepaid_amount()`, `payable_rounding_amount()`, `payable_amount()` and `vat_breakdown()`. Decimal accessors return `Decimal`; optional fields return `Option`.

`FinalizedInvoice::sign(self, signer: &InvoiceSigner)` returns `Result<SignedInvoice, SigningError>`. Signed metadata and XML access are described in [signing](https://docs.fatoority.com/rust/reference/invoice-signing/) and [XML](https://docs.fatoority.com/rust/reference/xml/).

## What an invoice contains

| Part | Contents |
| --- | --- |
| Data | Everything you set: identity, type, parties, notes, references, flags, items and adjustments. |
| Item | Description, quantity, unit, unit price, total, VAT rate, VAT amount and category. Positions start at zero. |
| Totals | Sum of lines, allowances, charges, taxable amount, VAT, total with VAT, prepaid amount, rounding, and amount to pay. |
| Hash | The [invoice hash](https://docs.fatoority.com/rust/reference/invoice-hash/). The next invoice carries it as its previous hash. |

A signed invoice also has the [signature details and QR code](https://docs.fatoority.com/rust/reference/invoice-signing/).
Reading an invoice from [XML](https://docs.fatoority.com/rust/reference/xml/) gives you the same data.
