// One simplified invoice: create, sign, validate, report, inspect the result.
import com.fatoora.*;
import com.google.gson.*;
import java.math.BigDecimal;
import java.math.BigInteger;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.time.Instant;
import java.time.temporal.ChronoUnit;
import java.util.UUID;
import java.util.function.Function;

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

    static JsonArray messages(BigInteger count, Function<BigInteger, ValidationMessage> get) {
        JsonArray result = new JsonArray();
        for (int i = 0; i < count.intValue(); i++) {
            try (ValidationMessage message = get.apply(BigInteger.valueOf(i))) {
                JsonObject item = new JsonObject();
                item.addProperty("code", message.getCode());
                item.addProperty("message", message.getMessage());
                result.add(item);
            }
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
            summary.add("info", messages(results.getInfoLen(), results::infoMessage));
            summary.add("warnings", messages(results.getWarningLen(), results::warningMessage));
            summary.add("errors", messages(results.getErrorLen(), results::errorMessage));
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

    /** Check the invoice strictly and keep the report, or every finding if a check fails. */
    static void validate(SignedInvoice signed, ChainPosition position, Path file) throws java.io.IOException {
        try (LocallyValidatedInvoice validated = signed.validateForIssuance(position);
             ZatcaValidationReport report = validated.report()) {
            write(file, report.toJson());
        } catch (IssuanceValidationException error) {
            write(file, error.getDetailsJson());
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
            builder.setIssueDatetime(Instant.now().truncatedTo(ChronoUnit.SECONDS).toString());
            builder.setCurrency("SAR");
            builder.setChainPosition(position);
            builder.setVatCategory(VatCategory.Standard);
            builder.setSeller(text(seller, "name"), address, text(seller, "vat_id"), text(seller, "crn"), "CRN");
            builder.addPaymentMeans(cash);
            builder.addLineItem("دفتر", new BigDecimal("2"), "PCE", new BigDecimal("50"),
                new BigDecimal("15"), VatCategory.Standard);
            return builder.build();
        }
    }

    static void run(String inputPath, boolean submit) throws Exception {
        // Read credentials before creating an invoice; never write them into artifacts.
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
                         signed, credentials, ClearanceMode.Disabled, "en")) {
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
