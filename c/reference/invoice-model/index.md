# Invoice model

Source: https://docs.fatoority.com/c/reference/invoice-model/

A builder takes your invoice data and calculates the VAT and totals. For a first
invoice, follow [the guide](https://docs.fatoority.com/c/guides/invoice-creation/).

Building checks formats and amounts. It does not run ZATCA's business rules; use
[validation](https://docs.fatoority.com/c/reference/invoice-validation/) for those.

## Required fields

| Field | Set with | Expected value |
| --- | --- | --- |
| Type and subtype | The constructor | Tax invoice, prepayment, credit note or debit note; standard or simplified. Credit and debit notes also need the original invoice and a reason. |
| ID | `fatoora_invoice_builder_set_id` | Your invoice number, such as `INV-1001`. Not blank. |
| UUID | `fatoora_invoice_builder_set_uuid` | A new UUID for each invoice. Only checked for blank text. |
| Issue time | `fatoora_invoice_builder_set_issue_datetime` | Text in Riyadh time, such as `2026-10-15T12:30:00`. See [time of issue](https://docs.fatoority.com/c/reference/invoice-model/#issue-time). |
| Currency | `fatoora_invoice_builder_set_currency` | An ISO code, such as `SAR`. |
| Previous invoice hash | `fatoora_invoice_builder_set_previous_invoice_hash` | The [invoice hash](https://docs.fatoority.com/c/reference/invoice-hash/) of this device's previous invoice, not a checksum of its file. The builder does not check the chain; a [chain position](https://docs.fatoority.com/c/reference/invoice-model/#chain-position) sets this and the counter together. |
| Invoice counter | `fatoora_invoice_builder_set_invoice_counter` | A whole number that goes up by one per invoice. |
| Seller | `fatoora_invoice_builder_set_seller` | Name, address and VAT number. Another ID, such as a CRN, is optional. |
| Payment means | `fatoora_invoice_builder_add_payment_means` | A payment code, such as `10` for cash. The code list is not checked. |
| Items | `fatoora_invoice_builder_add_line_item` | At least one, with a description, quantity, unit price before VAT, VAT rate and VAT category: standard, zero-rated, exempt or out of scope. |

A VAT rate is a percentage from 0 to 100 with at most two decimal places. Only the
standard category can have a rate above zero. Quantities and prices cannot be
negative, on credit notes either.

An invoice has no VAT category of its own. After you build or read one, its totals have the taxable
amount and the VAT [for each category and rate](https://docs.fatoority.com/c/guides/invoice-recipes/#vat-breakdown).

An address needs a country (`SA` or `SAU`), city, street, building number and postal
code. It can also have an additional street, additional number and district. If you do not have
a part, such as a building number, pass empty text: the invoice builds, and
[validation](https://docs.fatoority.com/c/reference/invoice-validation/) tells you what ZATCA expects. A VAT number is only checked for
blank text here; validation checks its format.

Text cannot have a character that XML does not allow, such as the separator U+001D that a barcode scanner can send. Building then fails and names
[the field](https://docs.fatoority.com/c/reference/errors/#details).

## Time of issue

An invoice states its date and time of issue in Riyadh time, such as `00:30:00`, or in UTC,
such as `21:30:00Z`. **Use Riyadh time.** Between 00:00 and 03:00 in Riyadh, the date in UTC is the
day before. A sale at 00:30 on 1 March would then have the date 28 February, which can put it into
the wrong VAT period.

Text without a zone, such as `2026-03-01T00:30:00`, is Riyadh time. Text with a `Z`, such as
`2026-02-28T21:30:00Z`, stays in UTC. Text can also end with the offset of Riyadh, `+03:00`. Another
offset or a fraction in text is an error.

The issue time that you read back is text with the offset that the invoice uses:
`2026-03-01T00:30:00+03:00` for Riyadh time, or `2026-02-28T21:30:00Z` for UTC. You can give it to
another invoice as it is, which then has the same date and time. Only a time of `24:00:00` in imported XML
reads as 00:00 on the next day.

## Chain position

**New in 0.9** Each device numbers its invoices from 1, and every invoice has the
[hash of the one before](https://docs.fatoority.com/c/concepts/e-invoicing/#invoices-form-a-chain). `FatooraChainPosition` works
out both values, so you do not add up counters or look up the fixed hash of the first invoice:

```c
FatooraChainPosition *position = NULL;
FatooraStatus status = has_last_invoice
    ? fatoora_chain_position_after(last_counter, last_hash, &position, &error)
    : fatoora_chain_position_first(&position, &error);
if (status == FATOORA_OK)
    status = fatoora_invoice_builder_set_chain_position(builder, position, &error);
fatoora_chain_position_free(position);
```

| To | Use |
| --- | --- |
| Follow a signed invoice you still have | `fatoora_chain_position_after_invoice` |
| Read the two values | `fatoora_chain_position_invoice_counter`, `fatoora_chain_position_previous_invoice_hash` |
| Make sure that a finished invoice has them | `fatoora_signed_invoice_ensure_chain_position`, or `fatoora_finalized_invoice_ensure_chain_position` before signing |

**You store the last invoice.** The position is only a calculation: it saves nothing and locks nothing.
Lock the device's last counter and hash while you issue an invoice, and save the new ones
[in the same transaction](https://docs.fatoority.com/c/guides/go-live/#3-keep-the-invoice-chain-safe). Pass the last invoice
you issued, whatever its type, and even if ZATCA rejected it.

**After a renewal, you decide where the chain goes on.** ZATCA's sources disagree on whether the
counter restarts at 1 with new production credentials, so [ask ZATCA](https://docs.fatoority.com/c/guides/renewal/#chain-after-renewal)
before you renew.

These are [validation errors](https://docs.fatoority.com/c/reference/errors/#details). `field` and `kind` say what is wrong:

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
| Buyer | `fatoora_invoice_builder_set_buyer` | Name, address and IDs. Needed for standard invoices; validation checks which IDs. |
| Buyer without an address | `fatoora_invoice_builder_set_buyer_without_address` | Name, with optional IDs. |
| More seller or buyer IDs | `fatoora_invoice_builder_add_seller_identifier`, `fatoora_invoice_builder_add_buyer_identifier` | A value and its scheme, such as `CRN`. Set the party first: the ID belongs to it, and setting the party again replaces its IDs too. |
| Note | `fatoora_invoice_builder_add_note` | Text with an optional language. |
| Discount on the invoice | `fatoora_invoice_builder_add_allowance` | An amount or percentage, with its own VAT category and rate. |
| Charge on the invoice | `fatoora_invoice_builder_add_charge` | The same, for delivery fees and other surcharges. |
| Exemption reason | `fatoora_invoice_builder_add_tax_exemption` | Reason code and text for a zero-rated, exempt or out-of-scope group. |
| Prepaid amount | `fatoora_invoice_builder_set_prepaid_amount` | Subtracted from the amount to pay. Added up from the [prepayment lines](https://docs.fatoority.com/c/guides/invoice-recipes/#deduct-a-prepayment) if you leave it out. |
| Payable rounding | `fatoora_invoice_builder_set_payable_rounding_amount` | Can be negative. |
| Billing reference | `fatoora_invoice_builder_add_billing_reference` | Another invoice this one refers to. |
| Purchase order, contract | `fatoora_invoice_builder_set_purchase_order_id`, `fatoora_invoice_builder_set_contract_id` | Their IDs. |
| Delivery dates | `fatoora_invoice_builder_set_delivery` | The actual and the latest date. |
| VAT in another currency | `fatoora_invoice_builder_set_tax_currency` | A currency and the VAT amount in it. |
| VAT per category | `fatoora_invoice_builder_add_vat_breakdown` | Only when you must supply the totals yourself. They are checked. |
| Flags | `fatoora_invoice_builder_set_flags` | Third party, nominal, export, summary and self-billed. |

`NULL` means "not given". An empty string is still a value. The IDs of the invoice, a line, an order, a contract, a referenced invoice, a party or an item must not be blank, and lose the spaces around them. The name of the seller must not be blank either.

## Build an item in steps

`fatoora_invoice_builder_add_line_item` covers an item with a quantity and a price. For more, use
`FatooraLineItemBuilder` and add the result with `fatoora_invoice_builder_add_item`.

| To | Use |
| --- | --- |
| Name the item | `fatoora_line_item_builder_set_item_name` |
| Set the quantity and unit | `fatoora_line_item_builder_set_invoiced_quantity`, `fatoora_line_item_builder_set_invoiced_quantity_unit_code` |
| Set the price before VAT | `fatoora_line_item_builder_set_item_net_price` |
| Price a pack of several units | `fatoora_line_item_builder_set_item_price_base_quantity` |
| Show a price before discount | `fatoora_line_item_builder_set_item_gross_price`, `fatoora_line_item_builder_set_item_price_discount` |
| Discount or charge the line | `fatoora_line_item_builder_add_allowance`, `fatoora_line_item_builder_add_charge` |
| Set the VAT | `fatoora_line_item_builder_set_vat_category`, `fatoora_line_item_builder_set_vat_rate`, `fatoora_line_item_builder_set_exemption` |
| Add your own, the buyer's or a standard item ID | `fatoora_line_item_builder_set_item_seller_identifier`, `fatoora_line_item_builder_set_item_buyer_identifier`, `fatoora_line_item_builder_set_item_standard_identifier` |
| Refer to another document, or state VAT subtotals of the line | `fatoora_line_item_builder_add_document_reference`, `fatoora_line_item_builder_add_tax_subtotal` |
| Supply line amounts yourself | `fatoora_line_item_builder_set_line_net_amount`, `fatoora_line_item_builder_set_line_vat_amount`, `fatoora_line_item_builder_set_line_amount_with_vat` |

A line for an advance payment has [a constructor of its own](https://docs.fatoority.com/c/guides/invoice-recipes/#deduct-a-prepayment).

### The amounts of a line

Two notebooks for SAR 60 each, with SAR 10 off each and 15% VAT:

| Amount | Example | Set with |
| --- | --- | --- |
| Unit price before the discount | 60 | `fatoora_line_item_builder_set_item_gross_price` |
| Discount per unit | 10 | `fatoora_line_item_builder_set_item_price_discount` |
| Unit price | 60 − 10 = 50 | `fatoora_line_item_builder_set_item_net_price` |
| Line total without VAT (net) | 2 × 50 = 100 | `fatoora_line_item_builder_set_line_net_amount` |
| Line VAT | 100 × 15% = 15 | `fatoora_line_item_builder_set_line_vat_amount` |
| Line total with VAT | 100 + 15 = 115 | `fatoora_line_item_builder_set_line_amount_with_vat` |

Set the first two, or only the unit price. The rest is calculated. All prices are without VAT.
A discount on the whole line, with `fatoora_line_item_builder_add_allowance`, lowers the line total and
not the unit price.

If you supply a line total yourself, it is [checked against the calculation](https://docs.fatoority.com/c/reference/numbers/#calculated-and-supplied-values).
A line VAT that you supply is kept and not compared, but it must be zero in a category other than standard.
[The recipes](https://docs.fatoority.com/c/guides/invoice-recipes/) show more lines.

A line item gives its amount with VAT (KSA-12) as `fatoora_invoice_line_item_gross_amount`, next to the
amount without VAT and the VAT amount, for example to show lines with VAT on a receipt. It is the value in
the XML: the two amounts added. It is `NULL` if the line leaves the amount out of the XML.
## Types and signatures

Building uses up the builder, even when it fails, and signing uses up the unsigned invoice.
Using either again fails.

Include `fatoora.h`. Functions return `FatooraStatus`; read output pointers only after success. On failure, inspect and free `FatooraError`. Release returned strings with `fatoora_string_free()` and objects with their matching `_free()` function. Optional input strings use `NULL`, not empty strings.

Enums: `FatooraInvoiceTypeKind` (`FATOORA_TAX`, `FATOORA_PREPAYMENT`, `FATOORA_CREDIT_NOTE`, `FATOORA_DEBIT_NOTE`), `FatooraInvoiceSubType` (`FATOORA_STANDARD`, `FATOORA_SIMPLIFIED`), and `FatooraVatCategory` (`FATOORA_VAT_EXEMPT`, `FATOORA_VAT_STANDARD`, `FATOORA_VAT_ZERO`, `FATOORA_VAT_OUT_OF_SCOPE`). A value that is not a declared enumerator returns `FATOORA_INVALID_INPUT`. Flags are an integer bitmask; combine `FatooraInvoiceFlag` constants `FATOORA_FLAG_THIRD_PARTY` (`1`), `FATOORA_FLAG_NOMINAL` (`2`), `FATOORA_FLAG_EXPORT` (`4`), `FATOORA_FLAG_SUMMARY` (`8`), and `FATOORA_FLAG_SELF_BILLED` (`16`). Use zero for no flags.

### Create an invoice

```c
FatooraStatus fatoora_invoice_builder_new(
    const FatooraInvoiceOptions *options,
    FatooraInvoiceBuilder **out, FatooraError **error);
FatooraStatus fatoora_invoice_builder_build(
    FatooraInvoiceBuilder *self,
    FatooraFinalizedInvoice **out, FatooraError **error);
```

`FatooraInvoiceOptions` contains `FatooraInvoiceTypeKind kind`, `FatooraInvoiceSubType subtype`, and optional `const char *original_id`, `original_uuid`, `original_date`, `reason`. Credit/debit notes require original ID and reason. Set unused optional pointers to `NULL`.

All setter functions take builder first and `FatooraError **error` last, return status, and have no output argument:

| Function suffix after `fatoora_invoice_builder_` | Value arguments |
| --- | --- |
| `set_id`, `set_uuid`, `set_issue_datetime`, `set_currency`, `set_previous_invoice_hash` | `const char *value` |
| `add_payment_means` | `const FatooraPaymentMeans *value` from `fatoora_payment_means_new(code, instruction, &means, &error)` |
| `set_invoice_counter` | `uint64_t value` |
| `set_chain_position` | `const FatooraChainPosition *value`, [both of them](https://docs.fatoority.com/c/reference/invoice-model/#chain-position) |
| `set_flags` | `int32_t value` (bitmask of `FATOORA_FLAG_*`) |
| `add_note` | `const char *language` (`NULL` for none), `const char *value` |
| `set_seller`, `set_buyer` | `const FatooraPartyOptions *options` |
| `add_line_item` | `const FatooraLineItemOptions *options` |

`FatooraPartyOptions` contains `name`, borrowed `const FatooraAddress *address`, `vat_id`, `other_id`, and `scheme`; text fields are `const char *`. The seller needs a VAT number. The buyer's VAT number and other ID are optional here; validation checks which one is needed. Create the address with `fatoora_address_new(&options, &address, &error)` using `FatooraAddressOptions`: country_code, city, street, building_number, postal_code, and optional additional_street/additional_number/district. Setters copy the address data.

`FatooraLineItemOptions` contains text fields `description`, `quantity`, `unit_code`, `unit_price`, `vat_rate`, and `FatooraVatCategory category`. Numbers are decimal strings.

A setter that rejects a value leaves the builder usable, so you can correct it. Always call `fatoora_invoice_builder_free()` in the end, also after building.

### Read invoice data

`fatoora_finalized_invoice_data(invoice, &data, &error)` and `fatoora_signed_invoice_data(invoice, &data, &error)` return an owned `FatooraInvoiceData` snapshot; free it with `fatoora_invoice_data_free`. Snapshots survive invoice destruction.

Data getters take `const FatooraInvoiceData *self`, the output pointer below, and `FatooraError **error`, and return status:

| Suffix after `fatoora_invoice_data_` | Output |
| --- | --- |
| `id`, `uuid`, `issue_datetime`, `issue_date`, `issue_time`, `currency`, `previous_invoice_hash`, `payment_means_code` | Owned `char **out` |
| `invoice_level_charge`, `invoice_level_discount` | Owned decimal text through `char **out` |
| `allowance_reason`, `original_invoice_reason`, `purchase_order_id`, `contract_id`, `payment_instruction`, `actual_delivery_date`, `latest_delivery_date`, `tax_currency`, `tax_currency_amount` | Optional owned text through `char **out`; `NULL` when absent |
| `invoice_counter` | `uint64_t *out` |
| `invoice_type_kind` | `FatooraInvoiceTypeKind *out` |
| `invoice_sub_type` | `FatooraInvoiceSubType *out` |
| `flags` | `uint8_t *out` bitmask of `FATOORA_FLAG_*` |
| `seller`, `buyer` | Owned `FatooraParty **out`; buyer may be `NULL` |
| `note` | Optional owned `FatooraInvoiceNote **out` |
| `original_invoice_ref` | Optional owned `FatooraOriginalInvoiceRef **out` |
| `line_items_len`, `adjustments_len`, `payment_means_len`, `notes_len`, `billing_references_len` | `size_t *out` |
| `line_item`, `adjustment`, `payment_means`, `note_at`, `billing_reference` | Extra `size_t index` argument, then an owned object |

`fatoora_finalized_invoice_totals` and `fatoora_signed_invoice_totals` return owned `FatooraInvoiceTotals **out`. Its getters have prefix `fatoora_invoice_totals_` and suffix `tax_inclusive`, `tax_amount`, `line_extension`, `allowance_total`, `charge_total`, `taxable_amount`, `prepaid_amount`, `payable_rounding_amount`, or `payable_amount`. Each takes the totals handle, returns decimal text through `char **out`, and accepts `FatooraError **error`. Free the text and then the snapshot with `fatoora_invoice_totals_free()`. `fatoora_invoice_totals_vat_breakdown_len` and `fatoora_invoice_totals_vat_breakdown` give the [totals per VAT category](https://docs.fatoority.com/c/guides/invoice-recipes/#vat-breakdown).

Use [XML](https://docs.fatoority.com/c/reference/xml/) for serialization and [signing](https://docs.fatoority.com/c/reference/invoice-signing/) for consuming signing operations and metadata.

## What an invoice contains

| Part | Contents |
| --- | --- |
| Data | Everything you set: identity, type, parties, notes, references, flags, items and adjustments. |
| Item | Description, quantity, unit, unit price, total, VAT rate, VAT amount and category. Positions start at zero. |
| Totals | Sum of lines, allowances, charges, taxable amount, VAT, total with VAT, prepaid amount, rounding, and amount to pay. |
| Hash | The [invoice hash](https://docs.fatoority.com/c/reference/invoice-hash/). The next invoice carries it as its previous hash. |

A signed invoice also has the [signature details and QR code](https://docs.fatoority.com/c/reference/invoice-signing/).
Reading an invoice from [XML](https://docs.fatoority.com/c/reference/xml/) gives you the same data.
