# Send your first sandbox invoice

Source: https://docs.fatoority.com/java/guides/sandbox-walkthrough/

You run one program that creates an invoice for SAR 115, signs it, checks it and
sends it to ZATCA's test system. First you run it offline, then for real.

## 1. Download the project

[Download the Java project](https://docs.fatoority.com/assets/examples/journey/java.zip)

Extract it into an empty folder, open a terminal there, and prepare it:

```sh
mvn -q compile
```

**Read the program**

```java
// One simplified invoice: create, sign, validate, report, inspect the result.
import com.fatoora.*;
import com.google.gson.*;
import java.math.BigDecimal;
import java.math.BigInteger;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.time.OffsetDateTime;
import java.util.List;
import java.util.UUID;

public class Main {
    static final Environment ENVIRONMENT = Environment.NonProduction; // Integration Sandbox only.
    static final Gson GSON = new GsonBuilder().setPrettyPrinting().serializeNulls().disableHtmlEscaping().create();

    static String required(String name) {
        String value = System.getenv(name);
        if (value == null || value.trim().isEmpty()) throw new IllegalStateException("Set " + name + " first");
        return value.trim();
    }

    static String read(String path) throws java.io.IOException {
        return new String(Files.readAllBytes(Paths.get(path)), StandardCharsets.UTF_8);
    }

    static void write(Path path, String text) throws java.io.IOException {
        Files.write(path, text.getBytes(StandardCharsets.UTF_8));
    }

    static String text(JsonObject data, String name) {
        if (!data.has(name)) throw new IllegalStateException("Missing input field: " + name);
        return data.get(name).getAsString();
    }

    static JsonArray messages(List<ValidationMessageData> messages) {
        JsonArray result = new JsonArray();
        for (ValidationMessageData message : messages) {
            JsonObject item = new JsonObject();
            item.addProperty("code", message.getCode());
            item.addProperty("message", message.getMessage());
            result.add(item);
        }
        return result;
    }

    static void handleResponse(ValidationResponse response, Path output) throws java.io.IOException {
        JsonObject summary = new JsonObject();
        try (ValidationResults results = response.validationResults()) {
            summary.addProperty("http_status", response.getHttpStatus());
            summary.addProperty("outcome", response.getOutcome().name());
            summary.addProperty("reporting_status", response.getReportingStatusRaw());
            summary.addProperty("validation_status", results.getStatusRaw());
            summary.add("info", messages(results.getInfos()));
            summary.add("warnings", messages(results.getWarnings()));
            summary.add("errors", messages(results.getErrors()));
        }
        write(output.resolve("response.json"), GSON.toJson(summary) + "\n");
        System.out.println(GSON.toJson(summary));
        response.ensureAccepted(); // A successful HTTP status alone is insufficient.
        System.out.println("Sandbox reporting accepted. Keep any warnings in response.json.");
    }

    /** The place after the last invoice of this device. The input has null if there is none. */
    static ChainPosition positionAfter(JsonElement last) {
        if (last == null) throw new IllegalStateException("Missing input field: last_invoice");
        if (last.isJsonNull()) return ChainPosition.first();
        JsonObject invoice = last.getAsJsonObject();
        return ChainPosition.after(new BigInteger(text(invoice, "counter")), text(invoice, "hash"));
    }

    /** Check the invoice strictly and keep its report, whether it passed or not. */
    static void validate(SignedInvoice signed, ChainPosition position, Path file) throws java.io.IOException {
        try (LocallyValidatedInvoice validated = signed.validateForIssuance(position);
             IssuanceReport report = validated.report()) {
            write(file, report.toJson());
        } catch (IssuanceValidationException error) {
            write(file, error.getReport().toJson());
            throw error;
        }
    }

    static FinalizedInvoice buildInvoice(JsonObject data, String uuid, ChainPosition position) {
        JsonObject seller = data.getAsJsonObject("seller");
        try (InvoiceBuilder builder = InvoiceBuilder.create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified);
             Address address = Address.create("SA", text(seller, "city"), text(seller, "street"),
                 text(seller, "building_number"), text(seller, "postal_code"), null,
                 text(seller, "additional_number"), text(seller, "district"));
             PaymentMeans cash = PaymentMeans.create("10")) {
            builder.setId(text(data, "invoice_id"));
            builder.setUuid(uuid);
            builder.setIssueDatetime(OffsetDateTime.now());
            builder.setCurrency("SAR");
            builder.setChainPosition(position);
            builder.setSeller(text(seller, "name"), address, text(seller, "vat_id"), text(seller, "crn"), "CRN");
            builder.addPaymentMeans(cash);
            builder.addLineItem("دفتر", new BigDecimal("2"), "PCE", new BigDecimal("50"),
                new BigDecimal("15"), VatCategory.Standard);
            return builder.build();
        }
    }

    static void run(String inputPath, boolean submit) throws Exception {
        // Read credentials before creating an invoice; never
        // write them into artifacts.
        String certificate = read(required("ZATCA_CERT_PATH"));
        String key = read(required("ZATCA_KEY_PATH"));
        String token = submit ? required("ZATCA_TOKEN") : null;
        String secret = submit ? required("ZATCA_SECRET") : null;
        JsonObject data = JsonParser.parseString(read(inputPath)).getAsJsonObject();
        String uuid = UUID.randomUUID().toString();
        Path output = Paths.get("runs", uuid);
        Files.createDirectories(output);
        System.out.println("Artifacts: " + output);
        JsonObject state = new JsonObject();
        state.addProperty("uuid", uuid);
        state.addProperty("invoice_id", text(data, "invoice_id"));
        state.addProperty("stage", "create");
        state.addProperty("submitted", false);
        write(output.resolve("state.json"), GSON.toJson(state) + "\n");
        try (ChainPosition position = positionAfter(data.get("last_invoice"));
             FinalizedInvoice invoice = buildInvoice(data, uuid, position);
             InvoiceSigner signer = InvoiceSigner.fromPem(certificate, key)) {
            state.addProperty("invoice_counter", position.getInvoiceCounter().toString());
            write(output.resolve("invoice.xml"), invoice.getXml());
            System.out.println("Created: SAR 100 net + SAR 15 VAT = SAR 115 payable");
            state.addProperty("stage", "sign");
            try (SignedInvoice signed = signer.sign(invoice)) {
                write(output.resolve("signed.xml"), signed.getXml());
                state.addProperty("invoice_hash", signed.getInvoiceHash());
                state.addProperty("stage", "validate");
                validate(signed, position, output.resolve("validation.json"));
                System.out.println("Local validation passed; inspect validation.json for warnings");
                if (!submit) {
                    state.addProperty("stage", "local_only");
                    System.out.println("Local run complete. No reporting request sent. "
                        + "Use --submit with sandbox credentials.");
                    return;
                }
                state.addProperty("stage", "report");
                state.addProperty("submitted", true); // Attempted; a failed connection leaves the outcome unknown.
                write(output.resolve("state.json"), GSON.toJson(state) + "\n");
                try (Config config = Config.create(ENVIRONMENT);
                     ZatcaClient client = ZatcaClient.create(config);
                     ProductionCsid credentials = ProductionCsid.create(ENVIRONMENT, null, token, secret);
                     ValidationResponse response = client.reportSimplifiedInvoice(
                         signed, credentials, "en")) {
                    handleResponse(response, output);
                }
                state.addProperty("stage", "accepted");
            }
        } catch (Exception error) {
            state.addProperty("error_type", error.getClass().getSimpleName());
            if (error instanceof FatooraException) {
                FatooraException failure = (FatooraException) error;
                JsonObject details = new JsonObject();
                details.addProperty("code", failure.getCode());
                details.add("details", JsonParser.parseString(failure.getDetailsJson()));
                write(output.resolve("error.json"), GSON.toJson(details) + "\n");
            }
            throw error;
        } finally {
            write(output.resolve("state.json"), GSON.toJson(state) + "\n");
        }
    }

    public static void main(String[] args) {
        try {
            String input = "input.json";
            boolean submit = false;
            for (int i = 0; i < args.length; i++) {
                if (args[i].equals("--submit")) submit = true; // Report to the Integration Sandbox.
                else if (args[i].equals("--input") && i + 1 < args.length) input = args[++i];
                else throw new IllegalArgumentException("Arguments: [--input input.json] [--submit]");
            }
            run(input, submit);
        } catch (Exception error) {
            System.err.println("Stopped: " + error.getMessage());
            System.err.println("No automatic retry. Inspect saved artifacts before another run.");
            System.exit(1);
        }
    }
}

```

## 2. Run it offline

Use the public practice certificate first. Nothing is sent.

```sh
curl -O https://docs.fatoority.com/assets/examples/certificate.pem
curl -O https://docs.fatoority.com/assets/examples/private-key.pem
```

**Linux, macOS**

```sh
export ZATCA_CERT_PATH=certificate.pem
export ZATCA_KEY_PATH=private-key.pem
mvn -q compile exec:java
```

**PowerShell**

```powershell
$env:ZATCA_CERT_PATH = "certificate.pem"
$env:ZATCA_KEY_PATH = "private-key.pem"
mvn -q compile exec:java
```

You should see:

```text
Artifacts: runs/<uuid>
Created: SAR 100 net + SAR 15 VAT = SAR 115 payable
Local validation passed; inspect validation.json for warnings
Local run complete. No reporting request sent. Use --submit with sandbox credentials.
```

The invoice is in `runs/<uuid>/signed.xml`.

If a check fails, for example because the VAT number is not the one in the certificate, the program
stops and prints the code of each error. `runs/<uuid>/validation.json` has
the same report as for an invoice that passed, now with the `outcome` `rejected`.

## 3. Get sandbox credentials

Follow [get credentials](https://docs.fatoority.com/java/guides/api/#get-credentials) with the sandbox. You end up with:

| You need | Where it comes from |
| --- | --- |
| Token | `binarySecurityToken` in the final response |
| Secret | `secret` in the final response |

ZATCA's [Developer Portal manual](https://www.zatca.gov.sa/en/E-Invoicing/SystemsDevelopers/ComplianceEnablementToolbox/Documents/Developer%20Portal%20User%20Manual.pdf)
(PDF) shows the portal's screens.

Keep the practice certificate and key. The sandbox does not issue a final certificate for your own
key: everyone gets this sample, so only its key can sign. In simulation and production you
[sign with the certificate in your credentials](https://docs.fatoority.com/java/guides/api/#use-the-certificate).

## 4. Send it to ZATCA

Set the token and secret:

**Linux, macOS**

```sh
export ZATCA_TOKEN='...'
export ZATCA_SECRET='...'
mvn -q compile exec:java "-Dexec.args=--submit"
```

**PowerShell**

```powershell
$env:ZATCA_TOKEN = '...'
$env:ZATCA_SECRET = '...'
mvn -q compile exec:java "-Dexec.args=--submit"
```

When ZATCA accepts the invoice, the last line is:

```text
Sandbox reporting accepted. Keep any warnings in response.json.
```

ZATCA's full response is in `response.json`, next to the invoice. For anything else,
see [what each result means](https://docs.fatoority.com/java/guides/api/#read-the-result) and
[common errors](https://docs.fatoority.com/java/guides/troubleshooting/).

## Send another one

Before the next run, change `input.json`:

- `invoice_id`: a new number
- `last_invoice`: the counter and hash of the last invoice, from `state.json` of the last run:

    ```json
    "last_invoice": { "counter": "1", "hash": "..." }
    ```

In a real application your database does this for you.

## What the sandbox cannot show

The sandbox checks the form of your requests but keeps no state about your devices or invoices, so
some of your code never runs there. Test these parts in [simulation](https://docs.fatoority.com/java/guides/go-live/) before production.

| | The sandbox | Expected in simulation and production | So you cannot test here |
| --- | --- | --- | --- |
| The same invoice twice | Accepts it again, as if it were new | Return HTTP 208 for a clearance and HTTP 409 for a report of a simplified invoice, for 24 hours | What your code does with a [duplicate](https://docs.fatoority.com/java/reference/send-again/), and sending an invoice again after a lost response |
| The cleared invoice | Has the public sample certificate, and a signature that is not from its key | Has ZATCA's signature | [Checking the signature](https://docs.fatoority.com/java/reference/cleared-invoices/) of a cleared invoice. It always fails here. Matching it with your invoice works. |
| The production certificate | The same sample for everyone, whatever key your CSR has | A certificate for the key of your CSR | Signing with your own key and the certificate from your credentials |
| A renewal | Returns the final credentials at once | Returns HTTP 428 with compliance credentials. You run the compliance checks and then ask for the final ones. | The [steps of a renewal](https://docs.fatoority.com/java/reference/credentials/#renewal) |
| An old invoice | A simplified invoice with an issue time 30 hours ago got no warning | Warn with `BR-KSA-98` after 24 hours | That your invoices arrive in time |

The first column is what we saw in sandbox calls with synthetic data in December 2026. ZATCA can change
the sandbox, and does not document these points. The second column is from ZATCA's documents and
announcements, not from calls of our own. The announcement about duplicates only names production. The pages on
[cleared invoices](https://docs.fatoority.com/development/cleared-invoice-evidence/), [renewals](https://docs.fatoority.com/development/renewal-evidence/)
and [credentials](https://docs.fatoority.com/development/binary-security-token-evidence/) have the sources.

## Next

- [Clear a standard (B2B) invoice](https://docs.fatoority.com/java/guides/api/#clear-a-standard-invoice)
- [Go live](https://docs.fatoority.com/java/guides/go-live/)
