# Invoice model

Source: https://docs.fatoority.com/csharp/reference/invoice-model/

A builder takes your invoice data and calculates the VAT and totals. For a first
invoice, follow [the guide](https://docs.fatoority.com/csharp/guides/invoice-creation/).

Building checks formats and amounts. It does not run ZATCA's business rules; use
[validation](https://docs.fatoority.com/csharp/reference/invoice-validation/) for those.

## Required fields

| Field | Set with | Expected value |
| --- | --- | --- |
| Type and subtype | The constructor | Tax invoice, prepayment, credit note or debit note; standard or simplified. Credit and debit notes also need the original invoice and a reason. |
| ID | `InvoiceBuilder.SetId` | Your invoice number, such as `INV-1001`. Not blank. |
| UUID | `InvoiceBuilder.SetUuid` | A new UUID for each invoice. Only checked for blank text. |
| Issue time | `InvoiceBuilder.SetIssueDatetime` | A `DateTimeOffset`, or text in Riyadh time such as `2026-10-15T12:30:00`. See [time of issue](https://docs.fatoority.com/csharp/reference/invoice-model/#issue-time). |
| Currency | `InvoiceBuilder.SetCurrency` | An ISO code, such as `SAR`. |
| Previous invoice hash | `InvoiceBuilder.SetPreviousInvoiceHash` | The [invoice hash](https://docs.fatoority.com/csharp/reference/invoice-hash/) of this device's previous invoice, not a checksum of its file. The builder does not check the chain; a [chain position](https://docs.fatoority.com/csharp/reference/invoice-model/#chain-position) sets this and the counter together. |
| Invoice counter | `InvoiceBuilder.SetInvoiceCounter` | A whole number that goes up by one per invoice. |
| Seller | `InvoiceBuilder.SetSeller` | Name, address and VAT number. Another ID, such as a CRN, is optional. |
| Payment means | `InvoiceBuilder.AddPaymentMeans` | A payment code, such as `10` for cash. The code list is not checked. |
| Items | `InvoiceBuilder.AddLineItem` | At least one, with a description, quantity, unit price before VAT, VAT rate and VAT category: standard, zero-rated, exempt or out of scope. |

A VAT rate is a percentage from 0 to 100 with at most two decimal places. Only the
standard category can have a rate above zero. Quantities and prices cannot be
negative, on credit notes either.

An invoice has no VAT category of its own. After you build or read one, its totals have the taxable
amount and the VAT [for each category and rate](https://docs.fatoority.com/csharp/guides/invoice-recipes/#vat-breakdown).

An address needs a country (`SA` or `SAU`), city, street, building number and postal
code. It can also have an additional street, additional number and district. If you do not have
a part, such as a building number, pass empty text: the invoice builds, and
[validation](https://docs.fatoority.com/csharp/reference/invoice-validation/) tells you what ZATCA expects. A VAT number is only checked for
blank text here; validation checks its format.

Text cannot have a character that XML does not allow, such as the separator U+001D that a barcode scanner can send. Building then fails and names
[the field](https://docs.fatoority.com/csharp/reference/errors/#details).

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

A `DateTime` works too if its `Kind` is `Utc` or `Local`. With `Unspecified`, as many values from a database have, it is
an `ArgumentException`: nobody can tell which time it is. Use `DateTime.SpecifyKind` or a `DateTimeOffset` then.

## Chain position

**New in 0.9** Each device numbers its invoices from 1, and every invoice has the
[hash of the one before](https://docs.fatoority.com/csharp/concepts/e-invoicing/#invoices-form-a-chain). `ChainPosition` works
out both values, so you do not add up counters or look up the fixed hash of the first invoice:

```csharp
using var position = lastInvoice is null
    ? ChainPosition.First()
    : ChainPosition.After(lastInvoice.Counter, lastInvoice.Hash);
builder.SetChainPosition(position);
```

| To | Use |
| --- | --- |
| Follow a signed invoice you still have | `ChainPosition.AfterInvoice(signed)` |
| Read the two values | `InvoiceCounter`, `PreviousInvoiceHash` |
| Make sure that a finished invoice has them | `signed.EnsureChainPosition(position)`. An unsigned `FinalizedInvoice` has the same method |

**You store the last invoice.** The position is only a calculation: it saves nothing and locks nothing.
Lock the device's last counter and hash while you issue an invoice, and save the new ones
[in the same transaction](https://docs.fatoority.com/csharp/guides/go-live/#3-keep-the-invoice-chain-safe). Pass the last invoice
you issued, whatever its type, and even if ZATCA rejected it.

**After a renewal, you decide where the chain goes on.** ZATCA's sources disagree on whether the
counter restarts at 1 with new production credentials, so [ask ZATCA](https://docs.fatoority.com/csharp/guides/renewal/#chain-after-renewal)
before you renew.

These are [validation errors](https://docs.fatoority.com/csharp/reference/errors/#details). `field` and `kind` say what is wrong:

| `field` | `kind` | Reason |
| --- | --- | --- |
| `invoice_counter` | `out_of_range` | The last counter is 0, or so large that no number follows it |
| `previous_invoice_hash` | `invalid_format` | The last hash is not the Base64 of a 32-byte SHA-256 digest. Hexadecimal text and the fixed hash of the first invoice are refused too. |
| `invoice_counter`, `previous_invoice_hash` | `mismatch` | The invoice has another value, or you also set the field on the builder to another value |

Setting the counter and the hash separately still works, and does none of these checks.

## Optional fields

Methods that start with `Set` replace the earlier value. Methods that start with
`Add` add one more entry.

| Field | Set with | Expected value |
| --- | --- | --- |
| Buyer | `InvoiceBuilder.SetBuyer` | Name, address and IDs. Needed for standard invoices; validation checks which IDs. |
| Buyer without an address | `InvoiceBuilder.SetBuyerWithoutAddress` | Name, with optional IDs. |
| More seller or buyer IDs | `InvoiceBuilder.AddSellerIdentifier`, `InvoiceBuilder.AddBuyerIdentifier` | A value and its scheme, such as `CRN`. Set the party first: the ID belongs to it, and setting the party again replaces its IDs too. |
| Note | `InvoiceBuilder.AddNote` | Text with an optional language. |
| Discount on the invoice | `InvoiceBuilder.AddAllowance` | An amount or percentage, with its own VAT category and rate. |
| Charge on the invoice | `InvoiceBuilder.AddCharge` | The same, for delivery fees and other surcharges. |
| Exemption reason | `InvoiceBuilder.AddTaxExemption` | Reason code and text for a zero-rated, exempt or out-of-scope group. |
| Prepaid amount | `InvoiceBuilder.SetPrepaidAmount` | Subtracted from the amount to pay. Added up from the [prepayment lines](https://docs.fatoority.com/csharp/guides/invoice-recipes/#deduct-a-prepayment) if you leave it out. |
| Payable rounding | `InvoiceBuilder.SetPayableRoundingAmount` | Can be negative. |
| Billing reference | `InvoiceBuilder.AddBillingReference` | Another invoice this one refers to. |
| Purchase order, contract | `InvoiceBuilder.SetPurchaseOrderId`, `InvoiceBuilder.SetContractId` | Their IDs. |
| Delivery dates | `InvoiceBuilder.SetDelivery` | The actual and the latest date. |
| VAT in another currency | `InvoiceBuilder.SetTaxCurrency` | A currency and the VAT amount in it. |
| VAT per category | `InvoiceBuilder.AddVatBreakdown` | Only when you must supply the totals yourself. They are checked. |
| Flags | `InvoiceBuilder.SetFlags` | Third party, nominal, export, summary and self-billed. |

`null` means "not given". An empty string is still a value. The IDs of the invoice, a line, an order, a contract, a referenced invoice, a party or an item must not be blank, and lose the spaces around them. The name of the seller must not be blank either.

## Build an item in steps

`InvoiceBuilder.AddLineItem` covers an item with a quantity and a price. For more, use
`LineItemBuilder` and add the result with `InvoiceBuilder.AddItem`.

| To | Use |
| --- | --- |
| Name the item | `LineItemBuilder.SetItemName` |
| Set the quantity and unit | `LineItemBuilder.SetInvoicedQuantity`, `LineItemBuilder.SetInvoicedQuantityUnitCode` |
| Set the price before VAT | `LineItemBuilder.SetItemNetPrice` |
| Price a pack of several units | `LineItemBuilder.SetItemPriceBaseQuantity` |
| Show a price before discount | `LineItemBuilder.SetItemGrossPrice`, `LineItemBuilder.SetItemPriceDiscount` |
| Discount or charge the line | `LineItemBuilder.AddAllowance`, `LineItemBuilder.AddCharge` |
| Set the VAT | `LineItemBuilder.SetVatCategory`, `LineItemBuilder.SetVatRate`, `LineItemBuilder.SetExemption` |
| Add your own, the buyer's or a standard item ID | `LineItemBuilder.SetItemSellerIdentifier`, `LineItemBuilder.SetItemBuyerIdentifier`, `LineItemBuilder.SetItemStandardIdentifier` |
| Refer to another document, or state VAT subtotals of the line | `LineItemBuilder.AddDocumentReference`, `LineItemBuilder.AddTaxSubtotal` |
| Supply line amounts yourself | `LineItemBuilder.SetLineNetAmount`, `LineItemBuilder.SetLineVatAmount`, `LineItemBuilder.SetLineAmountWithVat` |

A line for an advance payment has [a constructor of its own](https://docs.fatoority.com/csharp/guides/invoice-recipes/#deduct-a-prepayment).

### The amounts of a line

Two notebooks for SAR 60 each, with SAR 10 off each and 15% VAT:

| Amount | Example | Set with |
| --- | --- | --- |
| Unit price before the discount | 60 | `LineItemBuilder.SetItemGrossPrice` |
| Discount per unit | 10 | `LineItemBuilder.SetItemPriceDiscount` |
| Unit price | 60 − 10 = 50 | `LineItemBuilder.SetItemNetPrice` |
| Line total without VAT (net) | 2 × 50 = 100 | `LineItemBuilder.SetLineNetAmount` |
| Line VAT | 100 × 15% = 15 | `LineItemBuilder.SetLineVatAmount` |
| Line total with VAT | 100 + 15 = 115 | `LineItemBuilder.SetLineAmountWithVat` |

Set the first two, or only the unit price. The rest is calculated. All prices are without VAT.
A discount on the whole line, with `LineItemBuilder.AddAllowance`, lowers the line total and
not the unit price.

If you supply a line total yourself, it is [checked against the calculation](https://docs.fatoority.com/csharp/reference/numbers/#calculated-and-supplied-values).
A line VAT that you supply is kept and not compared, but it must be zero in a category other than standard.
[The recipes](https://docs.fatoority.com/csharp/guides/invoice-recipes/) show more lines.

A line item gives its amount with VAT (KSA-12) as `GrossAmount`, next to the
amount without VAT and the VAT amount, for example to show lines with VAT on a receipt. It is the value in
the XML: the two amounts added. It is null if the line leaves the amount out of the XML.
## Types and signatures

Building uses up the builder, even when it fails, and signing uses up the unsigned invoice.
Using either again fails.

Use the `Fatoora` namespace. Quantities, prices, rates and amounts are `decimal` in both directions; counters use `ulong`, codes use C# enums, and the flag mask uses `byte`. Leave out optional arguments, or pass `null`. Members throw on failure. Scalar getters are read-only properties and optional text is `string?`; getters returning owned objects stay methods. Dispose each owned object with `using`. Lists are properties, and [their items](https://docs.fatoority.com/csharp/reference/invoice-model/#lists) have nothing to dispose.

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

## Lists

Every list is a read-only `IReadOnlyList`. Its items are plain copies: they stay valid after you dispose the invoice,
two of them with the same content are equal, and you have nothing to dispose. Their classes have the name of the
class they are copied from and `Data`, such as `InvoiceLineItemData`. The invoice's own `InvoiceData` is not such a copy: dispose it.

```csharp
using var data = invoice.Data();
foreach (var item in data.LineItems)
{
    Console.WriteLine($"{item.Description}: {item.TotalAmount}");
    foreach (var allowance in item.Allowances)
        Console.WriteLine($"Discount: {allowance.Value}");
}
```

| Object | Its other lists |
| --- | --- |
| Line item | `Allowances`, `Charges`, `DocumentReferences`, `TaxSubtotals` |
| Payment means | `InstructionNotes` |
| Seller or buyer | `Identifiers` |
| Totals | `VatBreakdowns` |

`PaymentMeansList` ends in `List` because the deprecated method still has the name `PaymentMeans`.
The items can go into another invoice, for example when you credit all of this one:

```csharp
foreach (var item in data.LineItems) creditNote.AddItem(item);
```

The members that end in `Len`, and those that take an index, are deprecated.

## What an invoice contains

| Part | Contents |
| --- | --- |
| Data | Everything you set: identity, type, parties, notes, references, flags, items and adjustments. |
| Item | Description, quantity, unit, unit price, total, VAT rate, VAT amount and category. Positions start at zero. |
| Totals | Sum of lines, allowances, charges, taxable amount, VAT, total with VAT, prepaid amount, rounding, and amount to pay. |
| Hash | The [invoice hash](https://docs.fatoority.com/csharp/reference/invoice-hash/). The next invoice carries it as its previous hash. |

A signed invoice also has the [signature details and QR code](https://docs.fatoority.com/csharp/reference/invoice-signing/).
Reading an invoice from [XML](https://docs.fatoority.com/csharp/reference/xml/) gives you the same data.
