---
title: ZATCA VAT Amounts and Rounding
description: How {{ language }} code passes invoice amounts, and how fatoority rounds VAT and totals.
languages: [python, javascript, csharp, kotlin, java, dart, rust, c]
---

# Amounts and rounding

## Pass an amount

=== "Rust"

    `fatoora_core::Decimal` is parsed from text or converted from an integer with `Decimal::from`. Parsing returns `DecimalError` on invalid syntax or range. Numeric getters return `Decimal`.

    ```rust
    let price: fatoora_core::Decimal = "0.3333".parse()?;
    ```

=== "Python"

    Inputs accept `decimal.Decimal`, `str`, or `int`. Both `float` and `bool` are rejected. Numeric getters return `decimal.Decimal`.

    ```python
    from decimal import Decimal
    price = Decimal("0.3333")
    ```

=== "JavaScript"

    Pass quantities, prices, rates and amounts as decimal strings, such as `"0.3333"`. Numeric getters return strings. Avoid converting financial values to `Number`, which can lose precision.

=== "C#"

    Pass quantities, prices, rates and amounts as `decimal`, such as `0.3333m`; numeric getters return `decimal` (or `decimal?` when optional). Conversion is exact and does not depend on the culture. Returned values are normalized: `1.50m` comes back as `1.5m`, which compares equal.

=== "Kotlin"

    Pass quantities, prices, rates and amounts as `java.math.BigDecimal`; amount getters return `BigDecimal`. Conversion is exact. Compare values with `compareTo`, since returned values are normalized (`10.50` reads back as `10.5`).

=== "Java"

    Pass quantities, prices, rates and amounts as `java.math.BigDecimal`; amount getters return `BigDecimal`. Conversion is exact. Compare values with `compareTo`, since returned values are normalized (`10.50` reads back as `10.5`).

=== "Dart"

    Pass quantities, prices, rates and amounts as `Decimal`, which the package exports from [`package:decimal`](https://pub.dev/packages/decimal); amount getters return `Decimal`. Create values with `Decimal.parse('0.3333')` or `Decimal.fromInt(2)`, not from a `double`. Conversion is exact in both directions, and `10.50` equals `10.5`.

=== "C"

    Inputs are NUL-terminated UTF-8 decimal strings, such as `"0.3333"`. Numeric getters return owned text through `char **out`; release it with `fatoora_string_free()`. Check the returned `FatooraStatus` before reading the output.

Whichever way you pass an amount, nothing is rounded on the way in. Up to 28 decimal
places are kept. Text must look like `12.50`: no spaces, thousands separators or
exponents. A value that does not fit is an error.

The XML shows amounts of money with two decimal places. Quantities and unit prices keep
their full precision.

## How totals are calculated

Each step rounds half up, to two decimal places.

| Value | Calculation |
| --- | --- |
| Line total | Quantity × unit price ÷ price base, rounded, minus line discounts, plus line charges |
| Line VAT | Line total × rate, rounded |
| Taxable amount per VAT rate | Its line totals, minus invoice discounts, plus invoice charges |
| VAT per VAT rate | Taxable amount × rate, rounded |
| Invoice VAT | The sum of the VAT per rate |
| Prepaid amount | The amounts and VAT that the prepayment lines state |
| Amount to pay | Total with VAT, minus the prepaid amount, plus payable rounding |

The invoice VAT comes from the taxable amount per rate, **not from adding up the lines**.
Three lines of SAR 0.03 at 15% have VAT of 0.00 each, but the invoice VAT is 0.01.

The price base is one unless you price a pack of several units. It must be above zero.
A prepayment line adds to the prepaid amount and not to the sales total.

## Calculated and supplied values

You can leave out every total. If you do supply one, or read it from XML, it is
kept, and must pass the check in this table. A mismatch is an error that states both the expected and the supplied amount.

| Supplied value | Must be |
| --- | --- |
| Unit price | Exactly the gross price minus the price discount, when you give both |
| Line total | Within 0.01 of the calculation, with at most two decimals |
| Line VAT | Not negative, with at most two decimals. It is not compared with the calculation, because another system can round differently. The invoice VAT does not use it. |
| Line VAT in a category other than standard, when you build the line | Zero. A line read from XML keeps its amount. |
| Line total with VAT | Exactly the line total plus the line VAT |
| Prepaid amount, with prepayment lines | Exactly the sum of what they state |
| VAT that a prepayment line states, standard rate, in a new invoice | Taxable amount × rate. The advance invoice can have rounded the VAT of each line, so a difference is allowed: up to 1% of the taxable amount, up to 1.00 for amounts below 100, and never more than 100.00. For 330.00 at 15%, 46.20 to 52.80 is accepted. |
| VAT that a prepayment line states, other category, in a new invoice | Zero |
| Discount or charge with a percentage | Exactly the rounded result of base × percentage |
| Invoice VAT per standard rate | Within 0.01 per invoice line of the calculation |
| Invoice VAT per other category | Zero |
| Invoice VAT and totals | Consistent with the values above |

??? note "Half-even rounding in the supplied VAT check"
    The check on a supplied VAT per rate rounds half to even before it applies the
    tolerance, as ZATCA's rules do. For SAR 53.30 at 5% the library calculates 2.67. When you
    supply the VAT of a one-line invoice, 2.65 to 2.67 is accepted.

These checks are not ZATCA's business rules. [Validate the invoice](../guides/validation.md) for those.
