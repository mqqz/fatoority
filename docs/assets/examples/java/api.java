import com.fatoora.*;
import java.nio.file.*;
import java.nio.charset.StandardCharsets;
import java.util.Objects;

public class Main {
    static String read(String path) throws java.io.IOException {
        byte[] bytes = Files.readAllBytes(Paths.get(path));
        return new String(bytes, StandardCharsets.UTF_8);
    }
    static void write(String path, String text) throws java.io.IOException {
        Files.write(Paths.get(path), text.getBytes(StandardCharsets.UTF_8));
    }
    public static void main(String[] args) throws Exception {
        // Use credentials issued for this same environment.
        Environment environment = Environment.NonProduction;
        String token = Objects.requireNonNull(
            System.getenv("ZATCA_TOKEN"), "Set ZATCA_TOKEN first");
        String secret = Objects.requireNonNull(
            System.getenv("ZATCA_SECRET"), "Set ZATCA_SECRET first");
        try (Config config = Config.create(environment);
             ZatcaClient client = ZatcaClient.create(config);
             ProductionCsid credentials =
                 ProductionCsid.create(environment, null, token, secret);
             SignedInvoice invoice =
                 SignedInvoice.fromXml(read("signed.xml"));
             ValidationResponse response = client.reportSimplifiedInvoice(
                 invoice, credentials, "en")) {
            response.ensureAccepted();
            System.out.println("Invoice reporting accepted");
        }
    }
}
