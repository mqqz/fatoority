import com.fatoora.*;
import java.nio.file.*;
import java.nio.charset.StandardCharsets;

public class Main {
    static String read(String path) throws java.io.IOException {
        byte[] bytes = Files.readAllBytes(Paths.get(path));
        return new String(bytes, StandardCharsets.UTF_8);
    }
    static void write(String path, String text) throws java.io.IOException {
        Files.write(Paths.get(path), text.getBytes(StandardCharsets.UTF_8));
    }
    public static void main(String[] args) throws Exception {
        try (InvoiceSigner signer = InvoiceSigner.fromPem(
                read("certificate.pem"), read("private-key.pem"))) {
            write("signed.xml", signer.signXml(read("invoice.xml")));
        }
        System.out.println("Saved signed.xml");
    }
}
