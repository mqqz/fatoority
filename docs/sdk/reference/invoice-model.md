---
title: ZATCA Invoice Fields Reference
description: Every field you can set on a Saudi e-invoice in {{ language }}, which ones are required, and the data and totals you get back.
languages: [python, javascript, csharp, kotlin, java, dart, rust, c]
---

# Invoice model

A builder takes your invoice data and calculates the VAT and totals. For a first
invoice, follow [the guide](../guides/invoice-creation.md).

Building checks formats and amounts. It does not run ZATCA's business rules; use
[validation](invoice-validation.md) for those.

{% macro b(name, rust, dart=None) %}{% if dart %}{{ api("InvoiceBuilder." ~ name, rust="InvoiceBuilder::" ~ rust, dart="InvoiceBuilder." ~ dart) }}{% else %}{{ api("InvoiceBuilder." ~ name, rust="InvoiceBuilder::" ~ rust) }}{% endif %}{% endmacro %}
{% macro l(name, rust) %}{{ api("LineItemBuilder." ~ name, rust="LineItemBuilder::" ~ rust) }}{% endmacro %}

## Required fields

| Field | Set with | Expected value |
| --- | --- | --- |
| Type and subtype | The constructor | Tax invoice, prepayment, credit note or debit note; standard or simplified. Credit and debit notes also need the original invoice and a reason. |
| ID | {{ b("set_id", "id") }} | Your invoice number, such as `INV-1001`. Not blank. |
| UUID | {{ b("set_uuid", "uuid") }} | A new UUID for each invoice.{% if slug != "rust" %} Only checked for blank text.{% endif %} |
| Issue time | {{ b("set_issue_datetime", "issue_datetime", "setIssueDateTime") }} | {% if slug in ("csharp", "kotlin", "java", "javascript", "python", "dart", "rust") %}A {{ {"csharp": "`DateTimeOffset`", "kotlin": "`java.time.OffsetDateTime`", "java": "`java.time.OffsetDateTime`", "javascript": "`Date`", "python": "`datetime` with a time zone", "dart": "`DateTime`", "rust": "`Timestamp`, as `Timestamp::now().into()`"}[slug] }}{% if slug != "dart" %}, or text in Riyadh time such as `2026-10-15T12:30:00`{% endif %}. See [time of issue](#issue-time).{% else %}Text in Riyadh time, such as `2026-10-15T12:30:00`. See [time of issue](#issue-time).{% endif %} |
| Currency | {{ b("set_currency", "currency") }} | An ISO code, such as `SAR`. |
| Previous invoice hash | {{ b("set_previous_invoice_hash", "previous_invoice_hash") }} | The [invoice hash](invoice-hash.md) of this device's previous invoice, not a checksum of its file. The builder does not check the chain; a [chain position](#chain-position) sets this and the counter together. |
| Invoice counter | {{ b("set_invoice_counter", "invoice_counter") }} | A whole number that goes up by one per invoice. |
| Seller | {{ b("set_seller", "seller") }} | Name, address and VAT number. Another ID, such as a CRN, is optional. |
| Payment means | {{ b("add_payment_means", "payment_means") }} | A payment code, such as `10` for cash. The code list is not checked. |
| Items | {{ b("add_line_item", "line_item") }} | At least one, with a description, quantity, unit price before VAT, VAT rate and VAT category: standard, zero-rated, exempt or out of scope. |

A VAT rate is a percentage from 0 to 100 with at most two decimal places. Only the
standard category can have a rate above zero. Quantities and prices cannot be
negative, on credit notes either.

An invoice has no VAT category of its own. After you build or read one, its totals have the taxable
amount and the VAT [for each category and rate](../guides/invoice-recipes.md#vat-breakdown).

An address needs a country (`SA` or `SAU`), city, street, building number and postal
code. It can also have an additional street, additional number and district. If you do not have
a part, such as a building number, pass empty text: the invoice builds, and
[validation](invoice-validation.md) tells you what ZATCA expects. A VAT number is only checked for
blank text here; validation checks its format.

Text cannot have a character that XML does not allow, such as the separator U+001D that a barcode scanner can send. Building then fails and names
[the field](errors.md#details).

## Time of issue { #issue-time }

An invoice states its date and time of issue in Riyadh time, such as `00:30:00`, or in UTC,
such as `21:30:00Z`. **Use Riyadh time.** Between 00:00 and 03:00 in Riyadh, the date in UTC is the
day before. A sale at 00:30 on 1 March would then have the date 28 February, which can put it into
the wrong VAT period.

{% if slug != "c" %}
A time value is written in Riyadh time, whatever its time zone, and a fraction of a second is
dropped, not rounded.
{% endif %}
{% if slug != "dart" %}
Text without a zone, such as `2026-03-01T00:30:00`, is Riyadh time. Text with a `Z`, such as
`2026-02-28T21:30:00Z`, stays in UTC. Text can also end with the offset of Riyadh, `+03:00`. Another
offset or a fraction in text is an error.
{% endif %}

{% if slug == "rust" %}
`issue_datetime()` on the invoice data returns the same `IssueTimestamp`. A clone of it gives another
invoice the same date and time. Its `timestamp()` is the moment without the clock, and as text it has the
offset, as in `2026-03-01T00:30:00+03:00`. For a time of `chrono`, `time` or `jiff`, see
[dates and times](package.md#dates-and-times).
{% elif slug == "dart" %}
`issueDateTime` on the invoice data is in UTC, because a `DateTime` cannot have the offset of Riyadh. For
the date on the invoice, use `issueDate` and `issueTime`. Another invoice that you give this value is in
Riyadh time, also if the first one is in UTC, as every invoice from 0.8 is.
{% elif slug == "python" %}
`issue_datetime` on the invoice is a `datetime` with the offset that the invoice uses: `+03:00` for
Riyadh time, or UTC. So its date is the date on the invoice. Another invoice that you give this value is in
Riyadh time, also if the first one is in UTC, as every invoice from 0.8 is. To keep its date and time, pass
the text `f"{invoice.issue_date}T{invoice.issue_time}"`.
{% else %}
The issue time that you read back is text with the offset that the invoice uses:
`2026-03-01T00:30:00+03:00` for Riyadh time, or `2026-02-28T21:30:00Z` for UTC. You can give it to
another invoice as it is, which then has the same date and time. Only a time of `24:00:00` in imported XML
reads as 00:00 on the next day.
{% endif %}
{% if slug == "csharp" %}

A `DateTime` works too if its `Kind` is `Utc` or `Local`. With `Unspecified`, as many values from a database have, it is
an `ArgumentException`: nobody can tell which time it is. Use `DateTime.SpecifyKind` or a `DateTimeOffset` then.
{% endif %}

## Chain position

{% set position = "FatooraChainPosition" if slug == "c" else "ChainPosition" %}
**New in 0.9**{ .fy-new } Each device numbers its invoices from 1, and every invoice has the
[hash of the one before](../concepts/e-invoicing.md#invoices-form-a-chain). `{{ position }}` works
out both values, so you do not add up counters or look up the fixed hash of the first invoice:

=== "Rust"

    ```rust
    let position = match last_invoice {
        None => ChainPosition::first(),
        Some((counter, hash)) => ChainPosition::after(counter, hash.parse()?)?,
    };
    let builder = builder.chain_position(position);
    ```

=== "Python"

    ```python
    if last_invoice is None:
        position = ChainPosition.first()
    else:
        position = ChainPosition.after(last_invoice.counter, last_invoice.hash)
    builder.set_chain_position(position)  # Or InvoiceBuilder(..., chain_position=position)
    ```

=== "JavaScript"

    ```javascript
    const position = lastInvoice === null
      ? ChainPosition.first()
      : ChainPosition.after(lastInvoice.counter, lastInvoice.hash); // The counter is a bigint.
    builder.setChainPosition(position);
    ```

=== "C#"

    ```csharp
    using var position = lastInvoice is null
        ? ChainPosition.First()
        : ChainPosition.After(lastInvoice.Counter, lastInvoice.Hash);
    builder.SetChainPosition(position);
    ```

=== "Kotlin"

    ```kotlin
    val position = lastInvoice?.let { ChainPosition.after(it.counter, it.hash) } ?: ChainPosition.first()
    position.use { builder.setChainPosition(it) }
    ```

=== "Java"

    ```java
    try (ChainPosition position = lastInvoice == null
            ? ChainPosition.first()
            : ChainPosition.after(lastInvoice.counter, lastInvoice.hash)) {
        builder.setChainPosition(position);
    }
    ```

=== "Dart"

    ```dart
    final position = lastInvoice == null
        ? ChainPosition.first()
        : ChainPosition.after(lastInvoice.counter, lastInvoice.hash);
    builder.setChainPosition(position);
    ```

=== "C"

    ```c
    FatooraChainPosition *position = NULL;
    FatooraStatus status = has_last_invoice
        ? fatoora_chain_position_after(last_counter, last_hash, &position, &error)
        : fatoora_chain_position_first(&position, &error);
    if (status == FATOORA_OK)
        status = fatoora_invoice_builder_set_chain_position(builder, position, &error);
    fatoora_chain_position_free(position);
    ```

{% if slug == "rust" %}
{% set after_invoice, ensure, counter, previous = "ChainPosition::after_invoice(&signed)", "signed.ensure_chain_position(&position)", "invoice_counter()", "previous_invoice_hash()" %}
{% elif slug == "c" %}
{% set after_invoice, ensure, counter, previous = "fatoora_chain_position_after_invoice", "fatoora_signed_invoice_ensure_chain_position", "fatoora_chain_position_invoice_counter", "fatoora_chain_position_previous_invoice_hash" %}
{% elif slug == "python" %}
{% set after_invoice, ensure, counter, previous = "ChainPosition.after_invoice(signed)", "signed.ensure_chain_position(position)", "invoice_counter", "previous_invoice_hash" %}
{% elif slug == "java" %}
{% set after_invoice, ensure, counter, previous = "ChainPosition.afterInvoice(signed)", "signed.ensureChainPosition(position)", "getInvoiceCounter()", "getPreviousInvoiceHash()" %}
{% elif slug == "csharp" %}
{% set after_invoice, ensure, counter, previous = "ChainPosition.AfterInvoice(signed)", "signed.EnsureChainPosition(position)", "InvoiceCounter", "PreviousInvoiceHash" %}
{% else %}
{% set after_invoice, ensure, counter, previous = "ChainPosition.afterInvoice(signed)", "signed.ensureChainPosition(position)", "invoiceCounter", "previousInvoiceHash" %}
{% endif %}
| To | Use |
| --- | --- |
| Follow a signed invoice you still have | `{{ after_invoice }}` |
| Read the two values | `{{ counter }}`, `{{ previous }}` |
{% if slug == "c" %}
| Make sure that a finished invoice has them | `{{ ensure }}`, or `fatoora_finalized_invoice_ensure_chain_position` before signing |
{% else %}
| Make sure that a finished invoice has them | `{{ ensure }}`. An unsigned `FinalizedInvoice` has the same method |
{% endif %}

**You store the last invoice.** The position is only a calculation: it saves nothing and locks nothing.
Lock the device's last counter and hash while you issue an invoice, and save the new ones
[in the same transaction](../guides/go-live.md#3-keep-the-invoice-chain-safe). Pass the last invoice
you issued, whatever its type, and even if ZATCA rejected it.

**After a renewal, you decide where the chain goes on.** ZATCA's sources disagree on whether the
counter restarts at 1 with new production credentials, so [ask ZATCA](../guides/renewal.md#chain-after-renewal)
before you renew.

These are [validation errors](errors.md#details). `field` and `kind` say what is wrong:

| `field` | `kind` | Reason |
| --- | --- | --- |
| `invoice_counter` | `out_of_range` | The last counter is 0, or so large that no number follows it |
| `previous_invoice_hash` | `invalid_format` | The last hash is not the Base64 of a 32-byte SHA-256 digest. Hexadecimal text and the fixed hash of the first invoice are refused too. |
| `invoice_counter`, `previous_invoice_hash` | `mismatch` | The invoice has another value, or you also set the field on the builder to another value |

{% if slug == "javascript" %}
A counter below 0 or above 2^64 - 1 throws a `RangeError` instead, which is not a `FatooraError`.

{% endif %}
Setting the counter and the hash separately still works, and does none of these checks.

## Optional fields

{% if slug == "rust" %}
Methods named after a list, such as `note` or `allowance`, add an entry each time.
The others replace the earlier value.
{% else %}
Methods that start with `{{ "Set" if slug == "csharp" else "set" }}` replace the earlier value. Methods that start with
`{{ "Add" if slug == "csharp" else "add" }}` add one more entry.
{% endif %}

| Field | Set with | Expected value |
| --- | --- | --- |
| Buyer | {{ b("set_buyer", "buyer") }} | Name, address and IDs. Needed for standard invoices; validation checks which IDs. |
{% if slug not in ("rust", "python") %}
| Buyer without an address | {{ api("InvoiceBuilder.set_buyer_without_address") }} | Name, with optional IDs. |
{% endif %}
{% if slug == "rust" %}
| More seller or buyer IDs | {{ api("Party.identifier") }}, on the party before you set it | A value and its scheme, such as `CRN`. |
{% elif slug == "python" %}
| More seller or buyer IDs | `Party(..., identifiers=(...))` | `Identifier` values: a value and its scheme, such as `CRN`. |
{% else %}
| More seller or buyer IDs | {{ b("add_seller_identifier", "seller_identifier") }}, {{ b("add_buyer_identifier", "buyer_identifier") }} | A value and its scheme, such as `CRN`. Set the party first: the ID belongs to it, and setting the party again replaces its IDs too. |
{% endif %}
| Note | {{ b("add_note", "note") }} | Text with an optional language. |
| Discount on the invoice | {{ b("add_allowance", "allowance") }} | An amount or percentage, with its own VAT category and rate. |
| Charge on the invoice | {{ b("add_charge", "charge") }} | The same, for delivery fees and other surcharges. |
| Exemption reason | {{ b("add_tax_exemption", "tax_exemption") }} | Reason code and text for a zero-rated, exempt or out-of-scope group. |
| Prepaid amount | {{ b("set_prepaid_amount", "prepaid_amount") }} | Subtracted from the amount to pay. Added up from the [prepayment lines](../guides/invoice-recipes.md#deduct-a-prepayment) if you leave it out. |
| Payable rounding | {{ b("set_payable_rounding_amount", "payable_rounding_amount") }} | Can be negative. |
| Billing reference | {{ b("add_billing_reference", "billing_reference") }} | Another invoice this one refers to. |
| Purchase order, contract | {{ b("set_purchase_order_id", "purchase_order_id") }}, {{ b("set_contract_id", "contract_id") }} | Their IDs. |
| Delivery dates | {{ b("set_delivery", "delivery") }} | The actual and the latest date. |
| VAT in another currency | {{ b("set_tax_currency", "tax_currency") }} | A currency and the VAT amount in it. |
| VAT per category | {{ b("add_vat_breakdown", "vat_breakdown") }} | Only when you must supply the totals yourself. They are checked. |
| Flags | {{ b("set_flags", "flags") }} | Third party, nominal, export, summary and self-billed. |

{% if slug == "c" %}
`NULL` means "not given". An empty string is still a value. The IDs of the invoice, a line, an order, a contract, a referenced invoice, a party or an item must not be blank, and lose the spaces around them. The name of the seller must not be blank either.
{% elif slug == "rust" %}
`None` means "not given". An empty string is still a value. The IDs of the invoice, a line, an order, a contract, a referenced invoice, a party or an item must not be blank, and lose the spaces around them. The name of the seller must not be blank either.
{% elif slug == "python" %}
`None` means "not given". An empty string is still a value. The IDs of the invoice, a line, an order, a contract, a referenced invoice, a party or an item must not be blank, and lose the spaces around them. The name of the seller must not be blank either.
{% else %}
`null` means "not given". An empty string is still a value. The IDs of the invoice, a line, an order, a contract, a referenced invoice, a party or an item must not be blank, and lose the spaces around them. The name of the seller must not be blank either.
{% endif %}

## Build an item in steps

{{ b("add_line_item", "line_item") }} covers an item with a quantity and a price. For more, use
{{ api("LineItemBuilder") }} and add the result with {{ b("add_item", "line_item") }}.
{% if slug == "rust" %}
Start one with `LineItem::builder()`.
{% endif %}

| To | Use |
| --- | --- |
| Name the item | {{ l("set_item_name", "item_name") }} |
| Set the quantity and unit | {{ l("set_invoiced_quantity", "invoiced_quantity") }}, {{ l("set_invoiced_quantity_unit_code", "invoiced_quantity_unit_code") }} |
| Set the price before VAT | {{ l("set_item_net_price", "item_net_price") }} |
| Price a pack of several units | {{ l("set_item_price_base_quantity", "item_price_base_quantity") }} |
| Show a price before discount | {{ l("set_item_gross_price", "item_gross_price") }}, {{ l("set_item_price_discount", "item_price_discount") }} |
| Discount or charge the line | {{ l("add_allowance", "allowance") }}, {{ l("add_charge", "charge") }} |
| Set the VAT | {{ l("set_vat_category", "vat_category") }}, {{ l("set_vat_rate", "vat_rate") }}, {{ l("set_exemption", "exemption") }} |
| Add your own, the buyer's or a standard item ID | {{ l("set_item_seller_identifier", "item_seller_identifier") }}, {{ l("set_item_buyer_identifier", "item_buyer_identifier") }}, {{ l("set_item_standard_identifier", "item_standard_identifier") }} |
| Refer to another document, or state VAT subtotals of the line | {{ l("add_document_reference", "document_reference") }}, {{ l("add_tax_subtotal", "tax_subtotal") }} |
| Supply line amounts yourself | {{ l("set_line_net_amount", "line_net_amount") }}, {{ l("set_line_vat_amount", "line_vat_amount") }}, {{ l("set_line_amount_with_vat", "line_amount_with_vat") }} |

A line for an advance payment has [a constructor of its own](../guides/invoice-recipes.md#deduct-a-prepayment).

### The amounts of a line { #line-amounts }

Two notebooks for SAR 60 each, with SAR 10 off each and 15% VAT:

| Amount | Example | Set with |
| --- | --- | --- |
| Unit price before the discount | 60 | {{ l("set_item_gross_price", "item_gross_price") }} |
| Discount per unit | 10 | {{ l("set_item_price_discount", "item_price_discount") }} |
| Unit price | 60 − 10 = 50 | {{ l("set_item_net_price", "item_net_price") }} |
| Line total without VAT (net) | 2 × 50 = 100 | {{ l("set_line_net_amount", "line_net_amount") }} |
| Line VAT | 100 × 15% = 15 | {{ l("set_line_vat_amount", "line_vat_amount") }} |
| Line total with VAT | 100 + 15 = 115 | {{ l("set_line_amount_with_vat", "line_amount_with_vat") }} |

Set the first two, or only the unit price. The rest is calculated. All prices are without VAT.
A discount on the whole line, with {{ l("add_allowance", "allowance") }}, lowers the line total and
not the unit price.

If you supply a line total yourself, it is [checked against the calculation](numbers.md#calculated-and-supplied-values).
A line VAT that you supply is kept and not compared, but it must be zero in a category other than standard.
[The recipes](../guides/invoice-recipes.md) show more lines.

A line item gives its amount with VAT (KSA-12) as `{{ "fatoora_invoice_line_item_gross_amount" if slug == "c" else name("gross_amount") }}`, next to the
amount without VAT and the VAT amount, for example to show lines with VAT on a receipt. It is the value in
the XML: the two amounts added. It is {{ "`None`" if slug in ("rust", "python") else "`NULL`" if slug == "c" else "null" }} if the line leaves the amount out of the XML.{% if slug == "python" %} Only a line that you read from an invoice has it: it is no argument of `InvoiceLineItem`.
{% endif %}

## Types and signatures

Building uses up the builder, even when it fails, and signing uses up the unsigned invoice.
{% if slug == "rust" %}
Each takes its object by value.
{% elif slug == "dart" %}
Further calls on either throw a `StateError`.
{% else %}
Using either again fails.
{% endif %}

=== "Rust"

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
    | `LineItem` | `LineItem::new(description, quantity, unit_code, unit_price, vat_rate, vat_category)?`. For a discount or for amounts of your own, use [`LineItem::builder()`](#build-an-item-in-steps). For an advance payment, use `LineItem::prepayment(description, reference, paid)?`. |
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

    `FinalizedInvoice::sign(self, signer: &InvoiceSigner)` returns `Result<SignedInvoice, SigningError>`. Signed metadata and XML access are described in [signing](invoice-signing.md) and [XML](xml.md).

=== "Python"

    ### Create an invoice

    Import from `fatoora`. Enum values are `InvoiceTypeKind.TAX`, `PREPAYMENT`, `CREDIT_NOTE`, `DEBIT_NOTE`; `InvoiceSubType.STANDARD` / `SIMPLIFIED`; and `VatCategory.EXEMPT`, `STANDARD`, `ZERO`, `OUT_OF_SCOPE`. Decimal inputs accept `decimal.Decimal`, a decimal string, or an integer; binary floats are rejected. Timestamps accept a timezone-aware `datetime` or text; see [time of issue](#issue-time); dates accept `datetime.date` or `"YYYY-MM-DD"`; UUIDs accept `uuid.UUID` or text.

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
    | `set_chain_position(chain_position: ChainPosition)` | [Both of them](#chain-position) |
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

    Methods: `line_item(index: int) -> InvoiceLineItem`, `compute_invoice_hash() -> str` (calculates the [invoice hash](invoice-hash.md)), and the queries `is_third_party()`, `is_nominal()`, `is_export()`, `is_summary()`, `is_self_billed()` and `is_simplified()`.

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

    `FinalizedInvoice.sign(signer: InvoiceSigner) -> SignedInvoice` signs. You can use the signer again. See [signing](invoice-signing.md) for metadata and [XML](xml.md) for serialization.

=== "JavaScript"

    Import from `fatoority`. All decimal arguments and amounts are strings; counters use `bigint`, indexes and the flag mask use `number`, and codes are enum classes. Leave out optional arguments, or pass `null`. Operations are synchronous and throw a `FatooraError` subclass on failure; a [wrong argument](errors.md) can throw an ordinary `TypeError` or `RangeError`. Value getters are read-only properties (`data.id`, `totals.taxAmount`) and optional text is `string | null`; getters returning native objects (`seller()`) or arrays of them (`lineItems()`) stay methods.

    Enums: `InvoiceTypeKind` (`Tax`, `Prepayment`, `CreditNote`, `DebitNote`), `InvoiceSubType` (`Standard`, `Simplified`), and `VatCategory` (`Exempt`, `Standard`, `Zero`, `OutOfScope`); pass them as `InvoiceTypeKind.Tax`, `VatCategory.Standard`, and so on. A returned enum's `.value` is the variant name, such as `'Standard'`. Flags are a `number` bitmask; build it from `InvoiceFlag` bits, for example `InvoiceFlag.Export.bit | InvoiceFlag.Summary.bit` (`1` third party, `2` nominal, `4` export, `8` summary, `16` self-billed). Use zero for no flags.

    ### Create an invoice

    | Call | Returns |
    | --- | --- |
    | `InvoiceBuilder.create(kind: InvoiceTypeKind, subtype: InvoiceSubType, originalId?, originalUuid?, originalDate?, reason?)` | `InvoiceBuilder` |
    | `addNote(language, value)` | `void` |
    | `setIssueDatetime(value: Date \| string)` | `void` |
    | `setSeller(name, address, vatId, otherId?, scheme?)` | `void` |
    | `setBuyer(name, address, vatId?, otherId?, scheme?)` | `void` |
    | `addLineItem(description, quantity, unitCode, unitPrice, vatRate, category: VatCategory)` | `void` |
    | `build()` | `FinalizedInvoice` |

    ### Create an address

    | Call | Returns |
    | --- | --- |
    | `Address.create(countryCode, city, street, buildingNumber, postalCode, additionalStreet?, additionalNumber?, district?)` | `Address` |

    ### Read invoice data

    `invoice.data()` returns an owned `InvoiceData` snapshot; `invoice.totals()` returns owned `InvoiceTotals`. Both are independent of invoice state.

    | Member | Value |
    | --- | --- |
    | `id`, `uuid`, `currency`, `previousInvoiceHash`, `paymentMeansCode`, `issueDatetime`, `issueDate`, `issueTime` | `string` |
    | `purchaseOrderId`, `contractId`, `paymentInstruction`, `taxCurrency`, `actualDeliveryDate`, `latestDeliveryDate`, `allowanceReason`, `originalInvoiceReason` | `string` or `null` |
    | `invoiceLevelCharge`, `invoiceLevelDiscount` | `string` |
    | `taxCurrencyAmount` | `string` or `null` |
    | `invoiceCounter` | `bigint` |
    | `flags` | `number` |
    | `invoiceTypeKind`, `invoiceSubType` | `InvoiceTypeKind`, `InvoiceSubType` |
    | `seller()` | `Party` |
    | `buyer()`, `note()`, `originalInvoiceRef()` | `Party`, `InvoiceNote`, `OriginalInvoiceRef`, or `null` |
    | `lineItems()` | `InvoiceLineItem[]` |
    | `adjustments()` | `AllowanceCharge[]`: the discounts and charges of the document |
    | `paymentMeans()` | `PaymentMeans[]` |
    | `notes()` | `InvoiceNote[]` |
    | `billingReferences()` | `OriginalInvoiceRef[]` |

    ### Totals

    | Member | Value |
    | --- | --- |
    | `lineExtension`, `allowanceTotal`, `chargeTotal`, `taxableAmount`, `taxAmount`, `taxInclusive`, `prepaidAmount`, `payableRoundingAmount`, `payableAmount` | `string` |
    | `vatBreakdown()` | `VatBreakdown[]`: the VAT for each category and rate |

    Items have the description, quantity, unit code, unit price, total, VAT rate, VAT amount and category.

=== "C#"

    Use the `Fatoora` namespace. Quantities, prices, rates and amounts are `decimal` in both directions; counters use `ulong`, codes use C# enums, and the flag mask uses `byte`. Leave out optional arguments, or pass `null`. Members throw on failure. Scalar getters are read-only properties and optional text is `string?`; getters returning owned objects stay methods. Dispose each owned object with `using`. Lists are properties, and [their items](#lists) have nothing to dispose.

    Enums: `InvoiceTypeKind` (`Tax`, `Prepayment`, `CreditNote`, `DebitNote`), `InvoiceSubType` (`Standard`, `Simplified`), and `VatCategory` (`Exempt`, `Standard`, `Zero`, `OutOfScope`); pass them as `InvoiceTypeKind.Tax`, `VatCategory.Standard`, and so on. Flags are a `byte` bitmask; build it by casting `InvoiceFlag` values, for example `(byte)(InvoiceFlag.Export | InvoiceFlag.Summary)` (`1` third party, `2` nominal, `4` export, `8` summary, `16` self-billed). Use zero for no flags.

    ### Create an invoice

    | Call | Returns |
    | --- | --- |
    | `InvoiceBuilder.Create(InvoiceTypeKind kind, InvoiceSubType subtype, string? originalId = null, string? originalUuid = null, string? originalDate = null, string? reason = null)` | `InvoiceBuilder` |
    | `AddNote(string? language, string value)` | `void` |
    | `SetIssueDatetime(DateTimeOffset value)`, or `(string value)` | `void` |
    | `SetSeller(string name, Address address, string vatId, string? otherId = null, string? scheme = null)` | `void` |
    | `SetBuyer(string name, Address address, string? vatId = null, string? otherId = null, string? scheme = null)` | `void` |
    | `AddLineItem(string description, decimal quantity, string unitCode, decimal unitPrice, decimal vatRate, VatCategory category)` | `void` |
    | `Build()` | `FinalizedInvoice` |

    ### Create an address

    | Call | Returns |
    | --- | --- |
    | `Address.Create(string countryCode, string city, string street, string buildingNumber, string postalCode, string? additionalStreet = null, string? additionalNumber = null, string? district = null)` | `Address` |

    ### Read invoice data

    `invoice.Data()` returns an owned `InvoiceData` snapshot; `invoice.Totals()` returns owned `InvoiceTotals`. Both survive disposal of the invoice.

    | Member | Returns |
    | --- | --- |
    | `Id`, `Uuid`, `Currency`, `PreviousInvoiceHash`, `PaymentMeansCode`, `IssueDatetime`, `IssueDate`, `IssueTime` | `string` |
    | `PurchaseOrderId`, `ContractId`, `PaymentInstruction`, `TaxCurrency`, `ActualDeliveryDate`, `LatestDeliveryDate`, `AllowanceReason`, `OriginalInvoiceReason` | `string?` |
    | `InvoiceLevelCharge`, `InvoiceLevelDiscount` | `decimal` |
    | `TaxCurrencyAmount` | `decimal?` |
    | `InvoiceCounter` | `ulong` |
    | `Flags` | `byte` |
    | `InvoiceTypeKind`, `InvoiceSubType` | `InvoiceTypeKind`, `InvoiceSubType` |
    | `Seller()` | `Party` |
    | `Buyer()`, `Note()`, `OriginalInvoiceRef()` | `Party?`, `InvoiceNote?`, `OriginalInvoiceRef?` |
    | `LineItems` | `IReadOnlyList<InvoiceLineItemData>` |
    | `Adjustments` | `IReadOnlyList<AllowanceChargeData>`: the discounts and charges of the document |
    | `PaymentMeansList` | `IReadOnlyList<PaymentMeansData>` |
    | `Notes` | `IReadOnlyList<InvoiceNoteData>` |
    | `BillingReferences` | `IReadOnlyList<OriginalInvoiceRefData>` |

    ### Totals

    | Member | Returns |
    | --- | --- |
    | `LineExtension`, `AllowanceTotal`, `ChargeTotal`, `TaxableAmount`, `TaxAmount`, `TaxInclusive`, `PrepaidAmount`, `PayableRoundingAmount`, `PayableAmount` | `decimal` |
    | `VatBreakdowns` | `IReadOnlyList<VatBreakdownData>`: the VAT for each category and rate |

    Items have the description, quantity, unit code, unit price, total, VAT rate, VAT amount and category.

=== "Kotlin"

    Use `com.fatoora`. Quantities, prices, rates and amounts are exact `java.math.BigDecimal` values; counters use `java.math.BigInteger`, codes use `com.fatoora` enums, and the flag mask uses `Int`. Optional values are nullable. Getters that return copied values are properties; getters that return native owners stay methods. Methods throw on failure. Close owned objects with `use`. Lists are properties, and [their items](#lists) have nothing to close.

    Enums: `InvoiceTypeKind` (`Tax`, `Prepayment`, `CreditNote`, `DebitNote`), `InvoiceSubType` (`Standard`, `Simplified`), and `VatCategory` (`Exempt`, `Standard`, `Zero`, `OutOfScope`); pass them as `InvoiceTypeKind.Tax`, `VatCategory.Standard`, and so on. Flags are an `Int` bitmask; build it from `InvoiceFlag` bits, for example `InvoiceFlag.Export.bit or InvoiceFlag.Summary.bit` (`1` third party, `2` nominal, `4` export, `8` summary, `16` self-billed). Use zero for no flags.

    ### Create an invoice

    | Call | Returns |
    | --- | --- |
    | `InvoiceBuilder.create(kind: InvoiceTypeKind, subtype: InvoiceSubType, originalId: String? = null, originalUuid: String? = null, originalDate: String? = null, reason: String? = null)` | `InvoiceBuilder` |
    | `addNote(language: String?, value: String)` | `Unit` |
    | `setIssueDatetime(value: OffsetDateTime)`, or `(value: String)` | `Unit` |
    | `setSeller(name: String, address: Address, vatId: String, otherId: String? = null, scheme: String? = null)` | `Unit` |
    | `setBuyer(name: String, address: Address, vatId: String? = null, otherId: String? = null, scheme: String? = null)` | `Unit` |
    | `addLineItem(description: String, quantity: BigDecimal, unitCode: String, unitPrice: BigDecimal, vatRate: BigDecimal, category: VatCategory)` | `Unit` |
    | `build()` | `FinalizedInvoice` |

    ### Create an address

    | Call | Returns |
    | --- | --- |
    | `Address.create(countryCode: String, city: String, street: String, buildingNumber: String, postalCode: String, additionalStreet: String? = null, additionalNumber: String? = null, district: String? = null)` | `Address` |

    ### Read invoice data

    `invoice.data()` returns an owned `InvoiceData` snapshot; `invoice.totals()` returns owned `InvoiceTotals`. Both are independent of invoice state.

    | Member | Returns |
    | --- | --- |
    | `id`, `uuid`, `currency`, `previousInvoiceHash`, `paymentMeansCode`, `issueDatetime`, `issueDate`, `issueTime` | `String` |
    | `purchaseOrderId`, `contractId`, `paymentInstruction`, `taxCurrency`, `actualDeliveryDate`, `latestDeliveryDate`, `allowanceReason`, `originalInvoiceReason` | `String?` |
    | `invoiceLevelCharge`, `invoiceLevelDiscount` | `BigDecimal` |
    | `taxCurrencyAmount` | `BigDecimal?` |
    | `invoiceCounter` | `java.math.BigInteger` |
    | `flags` | `Int` |
    | `invoiceTypeKind`, `invoiceSubType` | `InvoiceTypeKind`, `InvoiceSubType` |
    | `seller()` | `Party` |
    | `buyer()`, `note()`, `originalInvoiceRef()` | `Party?`, `InvoiceNote?`, `OriginalInvoiceRef?` |
    | `lineItems` | `List<InvoiceLineItemData>` |
    | `adjustments` | `List<AllowanceChargeData>`: the discounts and charges of the document |
    | `paymentMeans` | `List<PaymentMeansData>` |
    | `notes` | `List<InvoiceNoteData>` |
    | `billingReferences` | `List<OriginalInvoiceRefData>` |

    ### Totals

    | Member | Returns |
    | --- | --- |
    | `lineExtension`, `allowanceTotal`, `chargeTotal`, `taxableAmount`, `taxAmount`, `taxInclusive`, `prepaidAmount`, `payableRoundingAmount`, `payableAmount` | `BigDecimal` |
    | `vatBreakdown` | `List<VatBreakdownData>`: the VAT for each category and rate |

    Items have the description, quantity, unit code, unit price, total, VAT rate, VAT amount and category.

=== "Java"

    Import `com.fatoora.*`. Quantities, prices, rates and amounts use `java.math.BigDecimal`; counters use `BigInteger`, codes use `com.fatoora` enums, and the flag mask uses `int`. Optional values accept `null`, and you can leave out the ones at the end: `InvoiceBuilder.create(kind, subtype)`. Close owned objects with try-with-resources. [The items of a list](#lists) have nothing to close. Value getters use `getX()`, `isX()` or `hasX()`.

    Enums: `InvoiceTypeKind` (`Tax`, `Prepayment`, `CreditNote`, `DebitNote`), `InvoiceSubType` (`Standard`, `Simplified`), and `VatCategory` (`Exempt`, `Standard`, `Zero`, `OutOfScope`); pass them as `InvoiceTypeKind.Tax`, `VatCategory.Standard`, and so on. Flags are an `int` bitmask; build it from `InvoiceFlag` bits, for example `InvoiceFlag.Export.getBit() | InvoiceFlag.Summary.getBit()` (`1` third party, `2` nominal, `4` export, `8` summary, `16` self-billed). Use zero for no flags.

    ### Create an invoice

    | Call | Returns |
    | --- | --- |
    | `InvoiceBuilder.create(InvoiceTypeKind kind, InvoiceSubType subtype, String originalId, String originalUuid, String originalDate, String reason)` | `InvoiceBuilder` |
    | `addNote(String language, String value)` | `void` |
    | `setIssueDatetime(OffsetDateTime value)`, or `(String value)` | `void` |
    | `setSeller(String name, Address address, String vatId, String otherId, String scheme)` | `void` |
    | `setBuyer(String name, Address address, String vatId, String otherId, String scheme)` | `void` |
    | `addLineItem(String description, BigDecimal quantity, String unitCode, BigDecimal unitPrice, BigDecimal vatRate, VatCategory category)` | `void` |
    | `build()` | `FinalizedInvoice` |

    ### Create an address

    | Call | Returns |
    | --- | --- |
    | `Address.create(String countryCode, String city, String street, String buildingNumber, String postalCode, String additionalStreet, String additionalNumber, String district)` | `Address` |

    ### Read invoice data

    `invoice.data()` returns an owned `InvoiceData` snapshot; `invoice.totals()` returns owned `InvoiceTotals`. Both are independent of invoice state.

    | Method | Returns |
    | --- | --- |
    | `getId()`, `getUuid()`, `getCurrency()`, `getPreviousInvoiceHash()`, `getPaymentMeansCode()`, `getIssueDatetime()`, `getIssueDate()`, `getIssueTime()` | `String` |
    | `getPurchaseOrderId()`, `getContractId()`, `getPaymentInstruction()`, `getTaxCurrency()`, `getActualDeliveryDate()`, `getLatestDeliveryDate()`, `getAllowanceReason()`, `getOriginalInvoiceReason()` | `String`, or `null` |
    | `getInvoiceLevelCharge()`, `getInvoiceLevelDiscount()` | `BigDecimal` |
    | `getTaxCurrencyAmount()` | `BigDecimal`, or `null` |
    | `getInvoiceCounter()` | `BigInteger` |
    | `getFlags()` | `int` |
    | `getInvoiceTypeKind()`, `getInvoiceSubType()` | `InvoiceTypeKind`, `InvoiceSubType` |
    | `seller()` | `Party` |
    | `buyer()`, `note()`, `originalInvoiceRef()` | `Party`, `InvoiceNote`, `OriginalInvoiceRef`, or `null` |
    | `getLineItems()` | `List<InvoiceLineItemData>` |
    | `getAdjustments()` | `List<AllowanceChargeData>`: the discounts and charges of the document |
    | `getPaymentMeans()` | `List<PaymentMeansData>` |
    | `getNotes()` | `List<InvoiceNoteData>` |
    | `getBillingReferences()` | `List<OriginalInvoiceRefData>` |

    ### Totals

    | Method | Returns |
    | --- | --- |
    | `getLineExtension()`, `getAllowanceTotal()`, `getChargeTotal()`, `getTaxableAmount()`, `getTaxAmount()`, `getTaxInclusive()`, `getPrepaidAmount()`, `getPayableRoundingAmount()`, `getPayableAmount()` | `BigDecimal` |
    | `getVatBreakdown()` | `List<VatBreakdownData>`: the VAT for each category and rate |

    Items have the description, quantity, unit code, unit price, total, VAT rate, VAT amount and category.

=== "Dart"

    Import `package:fatoority/fatoority.dart`. Quantities, prices, rates and amounts are exact `Decimal` values, counters are `int`, timestamps are `DateTime`, and optional values are nullable. Methods throw on failure.

    Enums: `InvoiceTypeKind` (`tax`, `prepayment`, `creditNote`, `debitNote`), `InvoiceSubType` (`standard`, `simplified`) and `VatCategory` (`exempt`, `standard`, `zero`, `outOfScope`). Flags are a `Set<InvoiceFlag>`, such as `{InvoiceFlag.export, InvoiceFlag.summary}`; also `thirdParty`, `nominal` and `selfBilled`.

    ### Create an invoice

    | Call on `InvoiceBuilder` | Notes |
    | --- | --- |
    | `InvoiceBuilder(kind, subtype, {OriginalInvoiceRef? originalInvoice, String? reason})` | Credit and debit notes need the original invoice and a reason; other kinds reject them |
    | `setId(String)`, `setUuid(String)`, `setCurrency(String)`, `setPreviousInvoiceHash(String)` | |
    | `setIssueDateTime(DateTime)` | Written in Riyadh time; fractions of a second are dropped |
    | `setInvoiceCounter(int)`, `setFlags(Set<InvoiceFlag>)` | |
    | `setChainPosition(ChainPosition)` | The counter and the previous hash [together](#chain-position) |
    | `setSeller({name, address, vatId, otherId, scheme})` | `otherId` and `scheme` are optional |
    | `setBuyer({name, address, vatId, otherId, scheme})` | Only `name` and `address` are required |
    | `setBuyerWithoutAddress(name, {vatId, otherId, scheme})` | |
    | `addPaymentMeans(PaymentMeans)`, `addNote(String, {String? language})` | |
    | `addLineItem({description, quantity, unitCode, unitPrice, vatRate, category})` | All required |
    | `addItem(InvoiceLineItem)` | A line from `InvoiceLineItem(...)` or `LineItemBuilder` |
    | `build()` | Returns `FinalizedInvoice` |

    `Address({countryCode, city, street, buildingNumber, postalCode, additionalStreet, additionalNumber, district, province})` requires the first five values. `OriginalInvoiceRef(id, {uuid, issueDate, issueTime, documentTypeCode})` takes dates as `YYYY-MM-DD` strings.

    ### Read invoice data

    `invoice.data` returns an `InvoiceData` and `invoice.totals` an `InvoiceTotals`, on both finalized and signed invoices. Both are plain data that can be compared and sent to another isolate. Lists are `List` properties, with no length or index methods:

    | `InvoiceData` property | Type |
    | --- | --- |
    | `id`, `uuid`, `previousInvoiceHash`, `paymentMeansCode`, `currency` | `String` |
    | `issueDateTime` | `DateTime`; `issueDate` and `issueTime` hold the exact text |
    | `invoiceTypeKind`, `invoiceSubType`, `flags` | Enums; `Set<InvoiceFlag>` |
    | `invoiceCounter` | `int` |
    | `seller` / `buyer` | `Party` / `Party?` |
    | `lineItems`, `paymentMeans`, `adjustments`, `notes`, `billingReferences` | `List` |
    | `invoiceLevelCharge`, `invoiceLevelDiscount` | `Decimal` |
    | `taxCurrencyAmount` | `Decimal?` |
    | `allowanceReason`, `originalInvoiceReason`, `purchaseOrderId`, `contractId`, `paymentInstruction`, `actualDeliveryDate`, `latestDeliveryDate`, `taxCurrency` | `String?` |

    `InvoiceTotals` has the `Decimal` properties `taxInclusive`, `taxAmount`, `lineExtension`, `allowanceTotal`, `chargeTotal`, `taxableAmount`, `prepaidAmount`, `payableRoundingAmount` and `payableAmount`, and `vatBreakdown`, a `List<VatBreakdown>`. See [XML](xml.md) and [signing](invoice-signing.md) for document and signature operations.

=== "C"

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
    | `set_chain_position` | `const FatooraChainPosition *value`, [both of them](#chain-position) |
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

    `fatoora_finalized_invoice_totals` and `fatoora_signed_invoice_totals` return owned `FatooraInvoiceTotals **out`. Its getters have prefix `fatoora_invoice_totals_` and suffix `tax_inclusive`, `tax_amount`, `line_extension`, `allowance_total`, `charge_total`, `taxable_amount`, `prepaid_amount`, `payable_rounding_amount`, or `payable_amount`. Each takes the totals handle, returns decimal text through `char **out`, and accepts `FatooraError **error`. Free the text and then the snapshot with `fatoora_invoice_totals_free()`. `fatoora_invoice_totals_vat_breakdown_len` and `fatoora_invoice_totals_vat_breakdown` give the [totals per VAT category](../guides/invoice-recipes.md#vat-breakdown).

    Use [XML](xml.md) for serialization and [signing](invoice-signing.md) for consuming signing operations and metadata.

{% if slug in ("csharp", "kotlin", "java", "javascript") %}
## Lists { #lists }

{% set release = "dispose" if slug == "csharp" else "close" %}
{% if slug == "javascript" %}
Every list is a method that returns an array. Use the usual array functions on it:
{% else %}
Every list is a read-only `{{ "IReadOnlyList" if slug == "csharp" else "List" }}`. Its items are plain copies: they stay valid after you {{ release }} the invoice,
two of them with the same content are equal, and you have nothing to {{ release }}. Their classes have the name of the
class they are copied from and `Data`, such as `InvoiceLineItemData`. The invoice's own `InvoiceData` is not such a copy: {{ release }} it.
{% endif %}

=== "JavaScript"

    ```javascript
    const data = invoice.data();
    for (const item of data.lineItems()) {
      console.log(item.description, item.totalAmount);
      for (const allowance of item.allowances()) console.log('Discount', allowance.value);
    }
    ```

=== "C#"

    ```csharp
    using var data = invoice.Data();
    foreach (var item in data.LineItems)
    {
        Console.WriteLine($"{item.Description}: {item.TotalAmount}");
        foreach (var allowance in item.Allowances)
            Console.WriteLine($"Discount: {allowance.Value}");
    }
    ```

=== "Kotlin"

    ```kotlin
    invoice.data().use { data ->
        for (item in data.lineItems) {
            println("${item.description}: ${item.totalAmount}")
            for (allowance in item.allowances) println("Discount: ${allowance.value}")
        }
    }
    ```

=== "Java"

    ```java
    try (InvoiceData data = invoice.data()) {
        for (InvoiceLineItemData item : data.getLineItems()) {
            System.out.println(item.getDescription() + ": " + item.getTotalAmount());
            for (AdjustmentData allowance : item.getAllowances())
                System.out.println("Discount: " + allowance.getValue());
        }
    }
    ```

=== "Other languages"

    Not in this language.

{% macro n(name) %}`{% if slug == "csharp" %}{{ name[0]|upper }}{{ name[1:] }}{% elif slug == "java" %}get{{ name[0]|upper }}{{ name[1:] }}(){% elif slug == "javascript" %}{{ name }}(){% else %}{{ name }}{% endif %}`{% endmacro %}
| Object | Its other lists |
| --- | --- |
| Line item | {{ n("allowances") }}, {{ n("charges") }}, {{ n("documentReferences") }}, {{ n("taxSubtotals") }} |
| Payment means | {{ n("instructionNotes") }} |
| Seller or buyer | {{ n("identifiers") }} |
| Totals | {{ n("vatBreakdowns") if slug == "csharp" else n("vatBreakdown") }} |

{% if slug == "csharp" %}
`PaymentMeansList` ends in `List` because the deprecated method still has the name `PaymentMeans`.
{% endif %}
{% if slug == "javascript" %}
They are methods, so write the parentheses: `results.errors().length`. Without them, `results.errors.length` is the number of
parameters of the method, and no error tells you.

{% endif %}
The items can go into another invoice, for example when you credit all of this one:

=== "JavaScript"

    ```javascript
    for (const item of invoice.data().lineItems()) creditNote.addItem(item);
    ```

=== "C#"

    ```csharp
    foreach (var item in data.LineItems) creditNote.AddItem(item);
    ```

=== "Kotlin"

    ```kotlin
    data.lineItems.forEach(creditNote::addItem)
    ```

=== "Java"

    ```java
    for (InvoiceLineItemData item : data.getLineItems()) creditNote.addItem(item);
    ```

=== "Other languages"

    Not in this language.

The members that end in {{ "`Len`" if slug != "java" else "`Len()`" }}, and those that take an index, are deprecated.

{% endif %}
## What an invoice contains

| Part | Contents |
| --- | --- |
| Data | Everything you set: identity, type, parties, notes, references, flags, items and adjustments. |
| Item | Description, quantity, unit, unit price, total, VAT rate, VAT amount and category. Positions start at zero. |
| Totals | Sum of lines, allowances, charges, taxable amount, VAT, total with VAT, prepaid amount, rounding, and amount to pay. |
| Hash | The [invoice hash](invoice-hash.md). The next invoice carries it as its previous hash. |

A signed invoice also has the [signature details and QR code](invoice-signing.md).
Reading an invoice from [XML](xml.md) gives you the same data.
