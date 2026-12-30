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
