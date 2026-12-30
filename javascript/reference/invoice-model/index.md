# Invoice model

Source: https://docs.fatoority.com/javascript/reference/invoice-model/

A builder takes your invoice data and calculates the VAT and totals. For a first
invoice, follow [the guide](https://docs.fatoority.com/javascript/guides/invoice-creation/).

Building checks formats and amounts. It does not run ZATCA's business rules; use
[validation](https://docs.fatoority.com/javascript/reference/invoice-validation/) for those.

## Required fields

| Field | Set with | Expected value |
| --- | --- | --- |
| Type and subtype | The constructor | Tax invoice, prepayment, credit note or debit note; standard or simplified. Credit and debit notes also need the original invoice and a reason. |
| ID | `InvoiceBuilder.setId` | Your invoice number, such as `INV-1001`. Not blank. |
| UUID | `InvoiceBuilder.setUuid` | A new UUID for each invoice. Only checked for blank text. |
| Issue time | `InvoiceBuilder.setIssueDatetime` | A `Date`, or text in Riyadh time such as `2026-10-15T12:30:00`. See [time of issue](https://docs.fatoority.com/javascript/reference/invoice-model/#issue-time). |
| Currency | `InvoiceBuilder.setCurrency` | An ISO code, such as `SAR`. |
| Previous invoice hash | `InvoiceBuilder.setPreviousInvoiceHash` | The [invoice hash](https://docs.fatoority.com/javascript/reference/invoice-hash/) of this device's previous invoice, not a checksum of its file. The builder does not check the chain; a [chain position](https://docs.fatoority.com/javascript/reference/invoice-model/#chain-position) sets this and the counter together. |
| Invoice counter | `InvoiceBuilder.setInvoiceCounter` | A whole number that goes up by one per invoice. |
| Seller | `InvoiceBuilder.setSeller` | Name, address and VAT number. Another ID, such as a CRN, is optional. |
| Payment means | `InvoiceBuilder.addPaymentMeans` | A payment code, such as `10` for cash. The code list is not checked. |
| Items | `InvoiceBuilder.addLineItem` | At least one, with a description, quantity, unit price before VAT, VAT rate and VAT category: standard, zero-rated, exempt or out of scope. |

A VAT rate is a percentage from 0 to 100 with at most two decimal places. Only the
standard category can have a rate above zero. Quantities and prices cannot be
negative, on credit notes either.

An invoice has no VAT category of its own. After you build or read one, its totals have the taxable
amount and the VAT [for each category and rate](https://docs.fatoority.com/javascript/guides/invoice-recipes/#vat-breakdown).

An address needs a country (`SA` or `SAU`), city, street, building number and postal
code. It can also have an additional street, additional number and district. If you do not have
a part, such as a building number, pass empty text: the invoice builds, and
[validation](https://docs.fatoority.com/javascript/reference/invoice-validation/) tells you what ZATCA expects. A VAT number is only checked for
blank text here; validation checks its format.

Text cannot have a character that XML does not allow, such as the separator U+001D that a barcode scanner can send. Building then fails and names
[the field](https://docs.fatoority.com/javascript/reference/errors/#details).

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

The issue time that you read back is text with the offset that the invoice uses:
`2026-03-01T00:30:00+03:00` for Riyadh time, or `2026-02-28T21:30:00Z` for UTC. You can give it to
another invoice as it is, which then has the same date and time. Only a time of `24:00:00` in imported XML
reads as 00:00 on the next day.

## Chain position

**New in 0.9** Each device numbers its invoices from 1, and every invoice has the
[hash of the one before](https://docs.fatoority.com/javascript/concepts/e-invoicing/#invoices-form-a-chain). `ChainPosition` works
out both values, so you do not add up counters or look up the fixed hash of the first invoice:

```javascript
const position = lastInvoice === null
  ? ChainPosition.first()
  : ChainPosition.after(lastInvoice.counter, lastInvoice.hash); // The counter is a bigint.
builder.setChainPosition(position);
```

| To | Use |
| --- | --- |
| Follow a signed invoice you still have | `ChainPosition.afterInvoice(signed)` |
| Read the two values | `invoiceCounter`, `previousInvoiceHash` |
| Make sure that a finished invoice has them | `signed.ensureChainPosition(position)`. An unsigned `FinalizedInvoice` has the same method |

**You store the last invoice.** The position is only a calculation: it saves nothing and locks nothing.
Lock the device's last counter and hash while you issue an invoice, and save the new ones
[in the same transaction](https://docs.fatoority.com/javascript/guides/go-live/#3-keep-the-invoice-chain-safe). Pass the last invoice
you issued, whatever its type, and even if ZATCA rejected it.

**After a renewal, you decide where the chain goes on.** ZATCA's sources disagree on whether the
counter restarts at 1 with new production credentials, so [ask ZATCA](https://docs.fatoority.com/javascript/guides/renewal/#chain-after-renewal)
before you renew.

These are [validation errors](https://docs.fatoority.com/javascript/reference/errors/#details). `field` and `kind` say what is wrong:

| `field` | `kind` | Reason |
| --- | --- | --- |
| `invoice_counter` | `out_of_range` | The last counter is 0, or so large that no number follows it |
| `previous_invoice_hash` | `invalid_format` | The last hash is not the Base64 of a 32-byte SHA-256 digest. Hexadecimal text and the fixed hash of the first invoice are refused too. |
| `invoice_counter`, `previous_invoice_hash` | `mismatch` | The invoice has another value, or you also set the field on the builder to another value |

A counter below 0 or above 2^64 - 1 throws a `RangeError` instead, which is not a `FatooraError`.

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
| Prepaid amount | `InvoiceBuilder.setPrepaidAmount` | Subtracted from the amount to pay. Added up from the [prepayment lines](https://docs.fatoority.com/javascript/guides/invoice-recipes/#deduct-a-prepayment) if you leave it out. |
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

A line for an advance payment has [a constructor of its own](https://docs.fatoority.com/javascript/guides/invoice-recipes/#deduct-a-prepayment).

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

If you supply a line total yourself, it is [checked against the calculation](https://docs.fatoority.com/javascript/reference/numbers/#calculated-and-supplied-values).
A line VAT that you supply is kept and not compared, but it must be zero in a category other than standard.
[The recipes](https://docs.fatoority.com/javascript/guides/invoice-recipes/) show more lines.

A line item gives its amount with VAT (KSA-12) as `grossAmount`, next to the
amount without VAT and the VAT amount, for example to show lines with VAT on a receipt. It is the value in
the XML: the two amounts added. It is null if the line leaves the amount out of the XML.
## Types and signatures

Building uses up the builder, even when it fails, and signing uses up the unsigned invoice.
Using either again fails.

Import from `fatoority`. All decimal arguments and amounts are strings; counters use `bigint`, indexes and the flag mask use `number`, and codes are enum classes. Leave out optional arguments, or pass `null`. Operations are synchronous and throw a `FatooraError` subclass on failure; a [wrong argument](https://docs.fatoority.com/javascript/reference/errors/) can throw an ordinary `TypeError` or `RangeError`. Value getters are read-only properties (`data.id`, `totals.taxAmount`) and optional text is `string | null`; getters returning native objects (`seller()`) or arrays of them (`lineItems()`) stay methods.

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

## Lists

Every list is a method that returns an array. Use the usual array functions on it:

```javascript
const data = invoice.data();
for (const item of data.lineItems()) {
  console.log(item.description, item.totalAmount);
  for (const allowance of item.allowances()) console.log('Discount', allowance.value);
}
```

| Object | Its other lists |
| --- | --- |
| Line item | `allowances()`, `charges()`, `documentReferences()`, `taxSubtotals()` |
| Payment means | `instructionNotes()` |
| Seller or buyer | `identifiers()` |
| Totals | `vatBreakdown()` |

They are methods, so write the parentheses: `results.errors().length`. Without them, `results.errors.length` is the number of
parameters of the method, and no error tells you.

The items can go into another invoice, for example when you credit all of this one:

```javascript
for (const item of invoice.data().lineItems()) creditNote.addItem(item);
```

The members that end in `Len`, and those that take an index, are deprecated.

## What an invoice contains

| Part | Contents |
| --- | --- |
| Data | Everything you set: identity, type, parties, notes, references, flags, items and adjustments. |
| Item | Description, quantity, unit, unit price, total, VAT rate, VAT amount and category. Positions start at zero. |
| Totals | Sum of lines, allowances, charges, taxable amount, VAT, total with VAT, prepaid amount, rounding, and amount to pay. |
| Hash | The [invoice hash](https://docs.fatoority.com/javascript/reference/invoice-hash/). The next invoice carries it as its previous hash. |

A signed invoice also has the [signature details and QR code](https://docs.fatoority.com/javascript/reference/invoice-signing/).
Reading an invoice from [XML](https://docs.fatoority.com/javascript/reference/xml/) gives you the same data.
