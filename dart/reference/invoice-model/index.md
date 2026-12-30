# Invoice model

Source: https://docs.fatoority.com/dart/reference/invoice-model/

A builder takes your invoice data and calculates the VAT and totals. For a first
invoice, follow [the guide](https://docs.fatoority.com/dart/guides/invoice-creation/).

Building checks formats and amounts. It does not run ZATCA's business rules; use
[validation](https://docs.fatoority.com/dart/reference/invoice-validation/) for those.

## Required fields

| Field | Set with | Expected value |
| --- | --- | --- |
| Type and subtype | The constructor | Tax invoice, prepayment, credit note or debit note; standard or simplified. Credit and debit notes also need the original invoice and a reason. |
| ID | `InvoiceBuilder.setId` | Your invoice number, such as `INV-1001`. Not blank. |
| UUID | `InvoiceBuilder.setUuid` | A new UUID for each invoice. Only checked for blank text. |
| Issue time | `InvoiceBuilder.setIssueDateTime` | A `DateTime`. See [time of issue](https://docs.fatoority.com/dart/reference/invoice-model/#issue-time). |
| Currency | `InvoiceBuilder.setCurrency` | An ISO code, such as `SAR`. |
| Previous invoice hash | `InvoiceBuilder.setPreviousInvoiceHash` | The [invoice hash](https://docs.fatoority.com/dart/reference/invoice-hash/) of this device's previous invoice, not a checksum of its file. The builder does not check the chain; a [chain position](https://docs.fatoority.com/dart/reference/invoice-model/#chain-position) sets this and the counter together. |
| Invoice counter | `InvoiceBuilder.setInvoiceCounter` | A whole number that goes up by one per invoice. |
| Seller | `InvoiceBuilder.setSeller` | Name, address and VAT number. Another ID, such as a CRN, is optional. |
| Payment means | `InvoiceBuilder.addPaymentMeans` | A payment code, such as `10` for cash. The code list is not checked. |
| Items | `InvoiceBuilder.addLineItem` | At least one, with a description, quantity, unit price before VAT, VAT rate and VAT category: standard, zero-rated, exempt or out of scope. |

A VAT rate is a percentage from 0 to 100 with at most two decimal places. Only the
standard category can have a rate above zero. Quantities and prices cannot be
negative, on credit notes either.

An invoice has no VAT category of its own. After you build or read one, its totals have the taxable
amount and the VAT [for each category and rate](https://docs.fatoority.com/dart/guides/invoice-recipes/#vat-breakdown).

An address needs a country (`SA` or `SAU`), city, street, building number and postal
code. It can also have an additional street, additional number and district. If you do not have
a part, such as a building number, pass empty text: the invoice builds, and
[validation](https://docs.fatoority.com/dart/reference/invoice-validation/) tells you what ZATCA expects. A VAT number is only checked for
blank text here; validation checks its format.

Text cannot have a character that XML does not allow, such as the separator U+001D that a barcode scanner can send. Building then fails and names
[the field](https://docs.fatoority.com/dart/reference/errors/#details).

## Time of issue

An invoice states its date and time of issue in Riyadh time, such as `00:30:00`, or in UTC,
such as `21:30:00Z`. **Use Riyadh time.** Between 00:00 and 03:00 in Riyadh, the date in UTC is the
day before. A sale at 00:30 on 1 March would then have the date 28 February, which can put it into
the wrong VAT period.

A time value is written in Riyadh time, whatever its time zone, and a fraction of a second is
dropped, not rounded.

`issueDateTime` on the invoice data is in UTC, because a `DateTime` cannot have the offset of Riyadh. For
the date on the invoice, use `issueDate` and `issueTime`. Another invoice that you give this value is in
Riyadh time, also if the first one is in UTC, as every invoice from 0.8 is.

## Chain position

**New in 0.9** Each device numbers its invoices from 1, and every invoice has the
[hash of the one before](https://docs.fatoority.com/dart/concepts/e-invoicing/#invoices-form-a-chain). `ChainPosition` works
out both values, so you do not add up counters or look up the fixed hash of the first invoice:

```dart
final position = lastInvoice == null
    ? ChainPosition.first()
    : ChainPosition.after(lastInvoice.counter, lastInvoice.hash);
builder.setChainPosition(position);
```

| To | Use |
| --- | --- |
| Follow a signed invoice you still have | `ChainPosition.afterInvoice(signed)` |
| Read the two values | `invoiceCounter`, `previousInvoiceHash` |
| Make sure that a finished invoice has them | `signed.ensureChainPosition(position)`. An unsigned `FinalizedInvoice` has the same method |

**You store the last invoice.** The position is only a calculation: it saves nothing and locks nothing.
Lock the device's last counter and hash while you issue an invoice, and save the new ones
[in the same transaction](https://docs.fatoority.com/dart/guides/go-live/#3-keep-the-invoice-chain-safe). Pass the last invoice
you issued, whatever its type, and even if ZATCA rejected it.

**After a renewal, you decide where the chain goes on.** ZATCA's sources disagree on whether the
counter restarts at 1 with new production credentials, so [ask ZATCA](https://docs.fatoority.com/dart/guides/renewal/#chain-after-renewal)
before you renew.

These are [validation errors](https://docs.fatoority.com/dart/reference/errors/#details). `field` and `kind` say what is wrong:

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
| Buyer | `InvoiceBuilder.setBuyer` | Name, address and IDs. Needed for standard invoices; validation checks which IDs. |
| Buyer without an address | `InvoiceBuilder.setBuyerWithoutAddress` | Name, with optional IDs. |
| More seller or buyer IDs | `InvoiceBuilder.addSellerIdentifier`, `InvoiceBuilder.addBuyerIdentifier` | A value and its scheme, such as `CRN`. Set the party first: the ID belongs to it, and setting the party again replaces its IDs too. |
| Note | `InvoiceBuilder.addNote` | Text with an optional language. |
| Discount on the invoice | `InvoiceBuilder.addAllowance` | An amount or percentage, with its own VAT category and rate. |
| Charge on the invoice | `InvoiceBuilder.addCharge` | The same, for delivery fees and other surcharges. |
| Exemption reason | `InvoiceBuilder.addTaxExemption` | Reason code and text for a zero-rated, exempt or out-of-scope group. |
| Prepaid amount | `InvoiceBuilder.setPrepaidAmount` | Subtracted from the amount to pay. Added up from the [prepayment lines](https://docs.fatoority.com/dart/guides/invoice-recipes/#deduct-a-prepayment) if you leave it out. |
| Payable rounding | `InvoiceBuilder.setPayableRoundingAmount` | Can be negative. |
| Billing reference | `InvoiceBuilder.addBillingReference` | Another invoice this one refers to. |
| Purchase order, contract | `InvoiceBuilder.setPurchaseOrderId`, `InvoiceBuilder.setContractId` | Their IDs. |
| Delivery dates | `InvoiceBuilder.setDelivery` | The actual and the latest date. |
| VAT in another currency | `InvoiceBuilder.setTaxCurrency` | A currency and the VAT amount in it. |
| VAT per category | `InvoiceBuilder.addVatBreakdown` | Only when you must supply the totals yourself. They are checked. |
| Flags | `InvoiceBuilder.setFlags` | Third party, nominal, export, summary and self-billed. |

`null` means "not given". An empty string is still a value. The IDs of the invoice, a line, an order, a contract, a referenced invoice, a party or an item must not be blank, and lose the spaces around them. The name of the seller must not be blank either.

## Build an item in steps

`InvoiceBuilder.addLineItem` covers an item with a quantity and a price. For more, use
`LineItemBuilder` and add the result with `InvoiceBuilder.addItem`.

| To | Use |
| --- | --- |
| Name the item | `LineItemBuilder.setItemName` |
| Set the quantity and unit | `LineItemBuilder.setInvoicedQuantity`, `LineItemBuilder.setInvoicedQuantityUnitCode` |
| Set the price before VAT | `LineItemBuilder.setItemNetPrice` |
| Price a pack of several units | `LineItemBuilder.setItemPriceBaseQuantity` |
| Show a price before discount | `LineItemBuilder.setItemGrossPrice`, `LineItemBuilder.setItemPriceDiscount` |
| Discount or charge the line | `LineItemBuilder.addAllowance`, `LineItemBuilder.addCharge` |
| Set the VAT | `LineItemBuilder.setVatCategory`, `LineItemBuilder.setVatRate`, `LineItemBuilder.setExemption` |
| Add your own, the buyer's or a standard item ID | `LineItemBuilder.setItemSellerIdentifier`, `LineItemBuilder.setItemBuyerIdentifier`, `LineItemBuilder.setItemStandardIdentifier` |
| Refer to another document, or state VAT subtotals of the line | `LineItemBuilder.addDocumentReference`, `LineItemBuilder.addTaxSubtotal` |
| Supply line amounts yourself | `LineItemBuilder.setLineNetAmount`, `LineItemBuilder.setLineVatAmount`, `LineItemBuilder.setLineAmountWithVat` |

A line for an advance payment has [a constructor of its own](https://docs.fatoority.com/dart/guides/invoice-recipes/#deduct-a-prepayment).

### The amounts of a line

Two notebooks for SAR 60 each, with SAR 10 off each and 15% VAT:

| Amount | Example | Set with |
| --- | --- | --- |
| Unit price before the discount | 60 | `LineItemBuilder.setItemGrossPrice` |
| Discount per unit | 10 | `LineItemBuilder.setItemPriceDiscount` |
| Unit price | 60 − 10 = 50 | `LineItemBuilder.setItemNetPrice` |
| Line total without VAT (net) | 2 × 50 = 100 | `LineItemBuilder.setLineNetAmount` |
| Line VAT | 100 × 15% = 15 | `LineItemBuilder.setLineVatAmount` |
| Line total with VAT | 100 + 15 = 115 | `LineItemBuilder.setLineAmountWithVat` |

Set the first two, or only the unit price. The rest is calculated. All prices are without VAT.
A discount on the whole line, with `LineItemBuilder.addAllowance`, lowers the line total and
not the unit price.

If you supply a line total yourself, it is [checked against the calculation](https://docs.fatoority.com/dart/reference/numbers/#calculated-and-supplied-values).
A line VAT that you supply is kept and not compared, but it must be zero in a category other than standard.
[The recipes](https://docs.fatoority.com/dart/guides/invoice-recipes/) show more lines.

A line item gives its amount with VAT (KSA-12) as `grossAmount`, next to the
amount without VAT and the VAT amount, for example to show lines with VAT on a receipt. It is the value in
the XML: the two amounts added. It is null if the line leaves the amount out of the XML.
## Types and signatures

Building uses up the builder, even when it fails, and signing uses up the unsigned invoice.
Further calls on either throw a `StateError`.

Import `package:fatoority/fatoority.dart`. Quantities, prices, rates and amounts are exact `Decimal` values, counters are `int`, timestamps are `DateTime`, and optional values are nullable. Methods throw on failure.

Enums: `InvoiceTypeKind` (`tax`, `prepayment`, `creditNote`, `debitNote`), `InvoiceSubType` (`standard`, `simplified`) and `VatCategory` (`exempt`, `standard`, `zero`, `outOfScope`). Flags are a `Set<InvoiceFlag>`, such as `{InvoiceFlag.export, InvoiceFlag.summary}`; also `thirdParty`, `nominal` and `selfBilled`.

### Create an invoice

| Call on `InvoiceBuilder` | Notes |
| --- | --- |
| `InvoiceBuilder(kind, subtype, {OriginalInvoiceRef? originalInvoice, String? reason})` | Credit and debit notes need the original invoice and a reason; other kinds reject them |
| `setId(String)`, `setUuid(String)`, `setCurrency(String)`, `setPreviousInvoiceHash(String)` | |
| `setIssueDateTime(DateTime)` | Written in Riyadh time; fractions of a second are dropped |
| `setInvoiceCounter(int)`, `setFlags(Set<InvoiceFlag>)` | |
| `setChainPosition(ChainPosition)` | The counter and the previous hash [together](https://docs.fatoority.com/dart/reference/invoice-model/#chain-position) |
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

`InvoiceTotals` has the `Decimal` properties `taxInclusive`, `taxAmount`, `lineExtension`, `allowanceTotal`, `chargeTotal`, `taxableAmount`, `prepaidAmount`, `payableRoundingAmount` and `payableAmount`, and `vatBreakdown`, a `List<VatBreakdown>`. See [XML](https://docs.fatoority.com/dart/reference/xml/) and [signing](https://docs.fatoority.com/dart/reference/invoice-signing/) for document and signature operations.

## What an invoice contains

| Part | Contents |
| --- | --- |
| Data | Everything you set: identity, type, parties, notes, references, flags, items and adjustments. |
| Item | Description, quantity, unit, unit price, total, VAT rate, VAT amount and category. Positions start at zero. |
| Totals | Sum of lines, allowances, charges, taxable amount, VAT, total with VAT, prepaid amount, rounding, and amount to pay. |
| Hash | The [invoice hash](https://docs.fatoority.com/dart/reference/invoice-hash/). The next invoice carries it as its previous hash. |

A signed invoice also has the [signature details and QR code](https://docs.fatoority.com/dart/reference/invoice-signing/).
Reading an invoice from [XML](https://docs.fatoority.com/dart/reference/xml/) gives you the same data.
