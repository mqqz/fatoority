import com.fatoora.*;
import java.io.IOException;
import java.math.BigInteger;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;

public class Main {
    static final Path BODY = Paths.get("response.body"), DETAILS = Paths.get("response.txt");

    // --8<-- [start:store]
    /** Keeps an answer. A database row with three columns works as well. */
    static void store(InvoiceOperation operation, int status, byte[] body) throws IOException {
        Files.write(BODY, body);
        Files.write(DETAILS, (operation + " " + status).getBytes(StandardCharsets.UTF_8));
    }

    /** Reads the answer again. This needs no client, invoice or credentials. */
    static ValidationResponse load() throws IOException {
        String[] details = new String(Files.readAllBytes(DETAILS), StandardCharsets.UTF_8).split(" ");
        return ValidationResponse.decodeResponse(
            InvoiceOperation.valueOf(details[0]), Integer.parseInt(details[1]), Files.readAllBytes(BODY));
    }
    // --8<-- [end:store]

    public static void main(String[] args) throws Exception {
        if (Files.exists(DETAILS)) {
            try (ValidationResponse response = load(); ValidationResults results = response.validationResults()) {
                System.out.println("Outcome: " + response.getOutcome());
                for (int i = 0; i < results.getWarningLen().intValue(); i++) {
                    try (ValidationMessage message = results.warningMessage(BigInteger.valueOf(i))) {
                        System.out.println("Warning: " + message.getCode());
                    }
                }
            }
        } else {
            // This is where your HTTP client gets ZATCA's answer. We made this one up.
            String body = "{\"validationResults\": {\"status\": \"WARNING\", \"warningMessages\": [{\"code\": \"BR-KSA-98\"}]}, "
                + "\"reportingStatus\": \"REPORTED\"}";
            store(InvoiceOperation.Reporting, 200, body.getBytes(StandardCharsets.UTF_8));
            System.out.println("Stored the answer. Run this again to read it.");
        }
    }
}
