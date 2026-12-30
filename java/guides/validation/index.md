# Validate an invoice

Source: https://docs.fatoority.com/java/guides/validation/

Find mistakes before ZATCA does. Every check works offline. Which one you run depends on what you want to know:

| You want to | Use |
| --- | --- |
| Send an invoice | [The strict check](https://docs.fatoority.com/java/guides/validation/#before-you-send-an-invoice), which fails unless the invoice passes |
| See what is wrong with an invoice | [The ZATCA check](https://docs.fatoority.com/java/guides/validation/#run-the-zatca-check), which gives you a report |
| Know only that the XML has the right structure | [The schema check](https://docs.fatoority.com/java/guides/validation/#check-only-the-schema) |

You need [a project with the package installed](https://docs.fatoority.com/java/#set-up-a-project) and
a sample invoice:

```sh
curl -O https://docs.fatoority.com/assets/examples/signed.xml
curl -O https://docs.fatoority.com/assets/examples/invoice.xml
curl -O https://docs.fatoority.com/assets/examples/previous-hash.txt
```

## Run the ZATCA check

The ZATCA check runs the business rules and checks the signature, the QR code and the previous invoice hash.

Save this file, or [download it](https://docs.fatoority.com/assets/examples/java/validation.java):

```java title="src/main/java/Main.java"
import com.fatoora.*;
import java.nio.file.*;
import java.nio.charset.StandardCharsets;

public class Main {
    static String read(String path) throws java.io.IOException {
        byte[] bytes = Files.readAllBytes(Paths.get(path));
        return new String(bytes, StandardCharsets.UTF_8);
    }
    public static void main(String[] args) throws Exception {
        String xml = read("invoice.xml");
        if (java.util.Arrays.asList(args).contains("--zatca")) {
            ZatcaValidationOptions options =
                new ZatcaValidationOptions(read("previous-hash.txt").trim());
            try (ZatcaValidationReport report =
                     Xml.validateZatca(xml, options)) {
                System.out.println(report.toJson());
                if (!report.isValid()) System.exit(1);
            }
        } else {
            Xml.validate(xml);
            System.out.println("XSD valid");
        }
    }
}

```

Run it:

```sh
mvn -q compile exec:java -Dexec.args="--zatca"
```

This sample is **not signed**, so the report lists signature and QR errors. That is
expected here. Run it on [an invoice you signed](https://docs.fatoority.com/java/guides/invoice-signing/) to see it pass.

The previous hash is the hash of the invoice before this one. In your
application, take it from your own records, not from the invoice you are checking.

## Read the report

| Result | What to do |
| --- | --- |
| Valid | Continue. Keep any warnings. |
| Not valid, with errors | Fix the invoice data. Each finding has a rule code and a message. |
| Not valid, but no errors | The check is incomplete. Usually the previous hash is missing. |

Check `ZatcaValidationReport.isValid` first,
then go through the findings of each stage.

## Before you send an invoice

**New in 0.9** The report is for finding mistakes, and it is easy to forget to read it. As the last step
before you store and send a signed invoice, use the strict check instead. It takes the signed invoice and its
[place in the chain](https://docs.fatoority.com/java/reference/invoice-model/#chain-position), and fails unless the invoice passes:

```java
try (LocallyValidatedInvoice validated = signed.validateForIssuance(position);
     SignedInvoice invoice = validated.invoice()) {
    for (ZatcaFindingData warning : validated.getWarnings()) {
        System.out.println(warning.getCode() + ": " + warning.getMessage());
    }
    // Store invoice.getXml(), then send invoice.
} catch (IssuanceValidationException error) {
    for (ZatcaFindingData finding : error.getFindings()) {
        System.err.println(finding.getCode() + ": " + finding.getMessage());
    }
}
```

Besides the ZATCA check, it compares the invoice counter and the certificate with the invoice.
To keep a record of the check, store the [issuance report](https://docs.fatoority.com/java/reference/invoice-validation/#issuance-report).
The result and the error both have it.
See the [strict check](https://docs.fatoority.com/java/reference/invoice-validation/#issuance) for the details.

## Check only the schema

The schema check is quick, and tells you that the XML has the structure of UBL 2.1. It does not run the
business rules, so an invoice that passes can still be rejected.

Run the same program without `--zatca`:

```sh
mvn -q compile exec:java
```

It prints `XSD valid`.

## Next

- [What local validation proves](https://docs.fatoority.com/java/concepts/validation/), and what only ZATCA can tell
- [Send the invoice to ZATCA](https://docs.fatoority.com/java/guides/api/)
- [Validation reference](https://docs.fatoority.com/java/reference/invoice-validation/)
