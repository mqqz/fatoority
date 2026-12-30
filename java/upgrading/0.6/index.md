# Upgrade from 0.5 to 0.6

Source: https://docs.fatoority.com/java/upgrading/0.6/

The `com.fatoora` API changes in four ways in 0.6: integer codes and Booleans
become enums, some class and method names change, value getters
become `getX()` methods with `BigDecimal` amounts, and native failures throw
one `BindingException` subclass per error code. The 0.5 getters,
`String` amount overloads and the
[renamed adjustment members](https://docs.fatoority.com/java/upgrading/0.6/#renamed-members-with-deprecated-aliases) remain
as deprecated members until 0.7. Other renamed
classes and methods do not, so the compiler reports each one.

**Gradle**

```kotlin
dependencies {
    implementation("com.fatoority:fatoority:0.6.0")
    // Android: com.fatoority:fatoority-android:0.6.0
}
```

**Maven**

```xml
<dependency>
  <groupId>com.fatoority</groupId>
  <artifactId>fatoority</artifactId>
  <version>0.6.0</version>
</dependency>
```

The JAR and AAR bundle their native libraries.

## Upgrade checklist

1. Replace integer codes and Booleans with enums: `Environment.NonProduction`
   for `0`, `InvoiceTypeKind.Tax` and `InvoiceSubType.Simplified` for `0, 1`,
   `VatCategory.Standard` for `1`, `ClearanceMode.Disabled` for `false`.
   The enum discriminants equal the old codes.
2. Rename classes and methods (see the [table below](https://docs.fatoority.com/java/upgrading/0.6/#renamed-names)):
   `Signer` to `InvoiceSigner`, `CsidCompliance`/`CsidProduction` to
   `ComplianceCsid`/`ProductionCsid`, `postCsrForCcsid`/`postCcsidForPcsid`
   to `requestComplianceCsid`/`requestProductionCsid`, `fromPropertiesStr` to `fromStr`, `hashBase64()` to `hash`.
3. Drop the `Config` argument from `Xml.validate` and `Xml.validateZatca`, and
   read the returned `ZatcaValidationReport` instead of parsing JSON.
4. Build once and work through the deprecation warnings.
   `address.city()` becomes `address.getCity()`. Optional text is a `String` that can be null, instead of a closeable
   `Text`. Pass `BigDecimal` amounts instead of strings.

## Build an invoice

**0.5**

```java
try (InvoiceBuilder builder = InvoiceBuilder.create(0, 1);
     Address address = Address.create("SA", "Riyadh", "King Fahd Road", "1234", "12222", null, "5678", "Olaya")) {
    builder.setPaymentMeansCode("10");
    builder.setVatCategory(1);
    builder.setSeller("Example Store", address, "399999999900003", "7003339333", "CRN");
    builder.addLineItem("Notebook", "2", "PCE", "50", "15", 1);
    builder.invoiceLevelDiscount("10");
    builder.allowanceReason("Loyalty discount");
    try (FinalizedInvoice invoice = builder.build(); InvoiceTotals totals = invoice.totals()) {
        String payable = totals.payableAmount();
    }
}
```

**0.6**

```java
try (InvoiceBuilder builder = InvoiceBuilder.create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified);
     Address address = Address.create("SA", "Riyadh", "King Fahd Road", "1234", "12222", null, "5678", "Olaya");
     PaymentMeans cash = PaymentMeans.create("10");
     Adjustment amount = Adjustment.amount(new BigDecimal("10"));
     Adjustment discount = amount.withReason("Loyalty discount", null);
     TaxExemption none = TaxExemption.create()) {
    builder.addPaymentMeans(cash);
    builder.setVatCategory(VatCategory.Standard);
    builder.setSeller("Example Store", address, "399999999900003", "7003339333", "CRN");
    builder.addLineItem("Notebook", new BigDecimal("2"), "PCE", new BigDecimal("50"), new BigDecimal("15"), VatCategory.Standard);
    builder.addAllowance(discount, VatCategory.Standard, new BigDecimal("15"), none);
    try (FinalizedInvoice invoice = builder.build(); InvoiceTotals totals = invoice.totals()) {
        BigDecimal payable = totals.getPayableAmount();
    }
}
```

`setPaymentMeansCode`, `setAllowance`, `allowanceReason`, `invoiceLevelCharge`
and `invoiceLevelDiscount` are gone from the builder. `addAllowance` and
`addCharge` append one entry each in the VAT category and at the rate you pass.
Returned amounts are normalized (`10.50` reads back as `10.5`); compare
`BigDecimal`s with `compareTo`, not `equals`.

## Sign, validate and report

**0.5**

```java
try (Config config = Config.create(0);
     ZatcaClient client = ZatcaClient.create(config);
     CsidProduction credentials = CsidProduction.create(0, null, token, secret);
     SignedInvoice invoice = SignedInvoice.fromXml(signedXml);
     ValidationResponse response = client.reportSimplifiedInvoice(invoice, credentials, false, "en")) {
    String json = Xml.validateZatca(config, signedXml, null);
    System.out.println(invoice.qrCode());
    response.ensureAccepted();
} catch (BindingException error) {
    System.err.println(error.getCode() + ": " + error.getDetailsJson());
}
```

**0.6**

```java
try (Config config = Config.create(Environment.NonProduction);
     ZatcaClient client = ZatcaClient.create(config);
     ProductionCsid credentials = ProductionCsid.create(Environment.NonProduction, null, token, secret);
     SignedInvoice invoice = SignedInvoice.fromXml(signedXml);
     ZatcaValidationReport report = Xml.validateZatca(signedXml);
     ValidationResponse response = client.reportSimplifiedInvoice(invoice, credentials, ClearanceMode.Disabled, "en")) {
    System.out.println(report.isValid() + " " + invoice.getQrCode());
    response.ensureAccepted();
} catch (ApiException error) {
    System.err.println("Rejected: " + error.getDetailsJson());
} catch (BindingException error) {
    System.err.println(error.getKind() + " (" + error.getCode() + "): " + error.getDetailsJson());
}
```

To bound each request, create the client with
`ZatcaClient.withTimeout(config, 30_000)` (milliseconds); a timeout
throws `NetworkException`.

## Errors

`BindingException` is now `open` and gains `getKind()`. Native failures
throw the subclass for their code: `InvalidInputException`,
`ValidationException`, `ParseException`, `XmlException`, `CryptoException`,
`IoException`, `NetworkException`, `UnauthorizedException`,
`InternalException` or `ApiException`. Existing `catch (BindingException)`
blocks keep catching everything; add narrower `catch` clauses before it where
you handle a specific failure.

## Renamed members with deprecated aliases

In the tables below, a property such as `invoice.hash` is the getter `invoice.getHash()`, and a type
that ends in `?` can be null.

The 0.5 names still compile
with a deprecation warning and are removed in 0.7.

| 0.5 | 0.6 |
| --- | --- |
| `Adjustment.percentage(base, percent)` | `Adjustment.percentOf(base, percent)` |
| `adjustment.withSuppliedAmount(amount)` | `adjustment.suppliedAmount(amount)` |
| `adjustment.percent()` | `adjustment.percentage` |
| `allowanceCharge.withoutVatRate()`, `vatBreakdown.withoutVatRate()` | `omitVatRate()` |

## Renamed names

None of these have a deprecated alias.

| 0.5 | 0.6 |
| --- | --- |
| `Config.create(0)` and other `Int` environment, invoice kind, subtype and VAT category arguments | `Environment`, `InvoiceTypeKind`, `InvoiceSubType`, `VatCategory` enums |
| `Boolean` charge argument of `AllowanceCharge.create` | `AdjustmentKind.Allowance`/`Charge` |
| `Boolean clearanceStatus` in `reportSimplifiedInvoice`, `clearStandardInvoice` and `prepare*` | `ClearanceMode.Disabled`/`Enabled` |
| `CsidCompliance`, `CsidProduction` | `ComplianceCsid`, `ProductionCsid` |
| `client.postCsrForCcsid(csr, otp)`, `postCcsidForPcsid(ccsid)` (and `prepare*`) | `client.requestComplianceCsid(csr, otp)`, `requestProductionCsid(ccsid)` |
| `Signer` | `InvoiceSigner` |
| `CsrProperties.fromPropertiesStr(text)`, `parseCsrConfigFile(path)` | `CsrProperties.fromStr(text)`, `fromFile(path)` |
| `invoice.hashBase64()` | `invoice.hash` (`signed.invoiceHash` is the stored digest) |
| `builder.flags(mask)`, `data.flagsRaw()` | `builder.setFlags(mask)`, `data.flags` |
| `builder.setTaxExemption(category, rate, exemption)` | `builder.addTaxExemption(category, rate, exemption)` |
| `builder.addDocumentAdjustment(charge, adjustment, category, rate, exemption)` | `builder.addAllowance(adjustment, category, rate, exemption)` or `addCharge(...)` |
| `builder.setNote(language, text)`, `setNoteWithoutLanguage(text)` | `builder.addNote(language, text)`, with `null` for no language |
| `builder.setPaymentMeansCode(code)` | `builder.addPaymentMeans(PaymentMeans.create(code))` |
| `builder.setAllowance(reason, amount)`, `allowanceReason`, `invoiceLevelCharge`, `invoiceLevelDiscount` | `addAllowance`/`addCharge` with `Adjustment.amount(amount).withReason(reason)` |
| `charge.isCharge()`, `item.adjustmentIsCharge(i)` | `charge.kind`, `item.adjustmentKind(i)` returning `AdjustmentKind` |
| `response.reportingStatus()` and the other status getters returning `Text?` | `ReportingStatus?`, `ClearanceStatus?`, `ValidationStatus?`, `MessageType?`; `*Raw` properties hold the text |
| `Xml.validate(config, xml)` | `Xml.validate(xml)` |
| `Xml.validateZatca(config, xml, optionsJson)` returning JSON text | `Xml.validateZatca(xml, optionsJson)` returning `ZatcaValidationReport`; `toJson()` gives the old text |
| `PaymentMeans.instructionNoteAt(i)`, `ZatcaStageReport.evaluatedAssertion(i)` returning `Text` | Return `String` |

Credential `requestId` is `null` when the credentials have no request ID.

The full list of changes is in the
[changelog](https://github.com/mqqz/fatoority/blob/main/CHANGELOG.md).
