import com.fatoora.*;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.Collections;
import java.util.List;
import java.util.Map;

public class Main {
    static final Path BODY = Paths.get("response.body"), DETAILS = Paths.get("response.txt");

    // --8<-- [start:store]
    /** Keeps an answer, also one that broke off or is too large. A database row with six columns works as well. */
    static void store(InvoiceOperation operation, ZatcaHttpResponse response) throws IOException {
        try (Bytes body = response.body()) {
            Files.write(BODY, body.toByteArray());
        }
        java.time.Duration wait = response.getRetryAfter();
        String details = operation + " " + response.getStatus() + " " + response.isComplete()
            + " " + response.getExceededLimit() + " " + (wait == null ? null : wait.getSeconds());
        Files.write(DETAILS, details.getBytes(StandardCharsets.UTF_8));
    }

    /**
     * Reads the answer again. This needs no client, invoice or credentials. An incomplete answer
     * throws the same kind of exception as before, and never gives the outcome of the part that arrived.
     */
    static ValidationResponse load() throws IOException {
        String[] details = new String(Files.readAllBytes(DETAILS), StandardCharsets.UTF_8).split(" ");
        // An exception keeps how long the server asked you to wait. A missing
        // value was written as "null".
        Map<String, List<String>> headers = details[4].equals("null")
            ? Collections.emptyMap() : Collections.singletonMap("Retry-After", Collections.singletonList(details[4]));
        Long exceededLimit = details[3].equals("null") ? null : Long.valueOf(details[3]);
        try (ZatcaHttpResponse response = ZatcaHttpResponse.create(
                 Integer.parseInt(details[1]), headers, Files.readAllBytes(BODY), Boolean.parseBoolean(details[2]), exceededLimit)) {
            return ValidationResponse.decodeResponse(InvoiceOperation.valueOf(details[0]), response);
        }
    }
    // --8<-- [end:store]

    public static void main(String[] args) throws Exception {
        if (Files.exists(DETAILS)) {
            try (ValidationResponse response = load(); ValidationResults results = response.validationResults()) {
                System.out.println("Outcome: " + response.getOutcome());
                for (ValidationMessageData message : results.getWarnings()) {
                    System.out.println("Warning: " + message.getCode());
                }
            }
        } else {
            // client.send(request) gives you ZATCA's
            // answer. We made this one up.
            String body = "{\"validationResults\": {\"status\": \"WARNING\", \"warningMessages\": [{\"code\": \"BR-KSA-98\"}]}, "
                + "\"reportingStatus\": \"REPORTED\"}";
            try (ZatcaHttpResponse response = ZatcaHttpResponse.create(
                     200, Collections.emptyMap(), body.getBytes(StandardCharsets.UTF_8))) {
                store(InvoiceOperation.Reporting, response);
            }
            System.out.println("Stored the answer. Run this again to read it.");
        }
    }
}
