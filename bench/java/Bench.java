// Compares the Fatoority Java API with the official ZATCA Java SDK 238-R3.4.8
// service classes on the frozen sdk-parity fixtures. Run through run.py.
import com.fatoora.InvoiceSigner;
import com.fatoora.Xml;
import com.fatoora.ZatcaValidationOptions;
import com.fatoora.ZatcaValidationReport;
import com.gazt.einvoicing.hashing.generation.service.impl.HashingGenerationServiceImpl;
import com.gazt.einvoicing.signing.service.impl.SigningServiceImpl;
import com.gazt.einvoicing.signing.service.model.InvoiceSigningResult;
import com.zatca.sdk.service.flow.ValidationProcessorImpl;
import com.zatca.sdk.service.validation.Result;
import com.zatca.sdk.util.ECDSAUtil;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.security.PrivateKey;
import java.util.ArrayList;
import java.util.Base64;
import java.util.Collections;
import java.util.List;
import java.util.Locale;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

public final class Bench {
    private static final Pattern PIH = Pattern.compile(
        "<cbc:ID>PIH</cbc:ID>\\s*<cac:Attachment>\\s*<cbc:EmbeddedDocumentBinaryObject[^>]*>([^<]+)<");
    private static final Pattern HASH = Pattern.compile("\"hash\"\\s*:\\s*\"([^\"]+)\"");

    interface Call {
        String run() throws Exception;
    }

    private static Path fixtures() {
        String root = System.getenv("FATOORA_BENCH_FIXTURES");
        if (root == null) {
            throw new IllegalStateException("Run through bench/java/run.py to set the fixture directory.");
        }
        return Path.of(root);
    }

    private static String read(Path path) throws Exception {
        return Files.readString(path, StandardCharsets.UTF_8);
    }

    private static String match(Pattern pattern, String text, String what) {
        Matcher matcher = pattern.matcher(text);
        if (!matcher.find()) {
            throw new IllegalStateException("missing " + what);
        }
        return matcher.group(1).trim();
    }

    private static ZatcaValidationOptions options(String pih) {
        return new ZatcaValidationOptions(pih);
    }

    private static PrivateKey officialKey(byte[] pkcs8) throws Exception {
        return ECDSAUtil.getPrivateKey(Base64.getEncoder().encodeToString(pkcs8));
    }

    private static String officialValidate(ValidationProcessorImpl validator, String xml) throws Exception {
        Result result = validator.run(xml);
        // Same pass rule as the SDK CLI: valid, or warnings without errors.
        if (!result.isValid() && (result.getWarning() == null || result.getError() != null)) {
            throw new IllegalStateException("official validation failed: " + result.getError());
        }
        return "valid";
    }

    private static String oursValidate(String xml, ZatcaValidationOptions options) {
        try (ZatcaValidationReport report = Xml.validateZatca(xml, options)) {
            if (!report.isValid()) {
                throw new IllegalStateException("our validation failed: " + report.toJson());
            }
        }
        return "valid";
    }

    // Fresh process: fixture reads, setup and one simplified-invoice operation.
    private static void cold(String impl, String op) throws Exception {
        Path root = fixtures();
        String xml = read(root.resolve("cases/simplified-invoice/" + (op.equals("validate") ? "sdk-signed.xml" : "input.xml")));
        byte[] cert = Files.readAllBytes(root.resolve("credentials/certificate.der"));
        byte[] key = Files.readAllBytes(root.resolve("credentials/private-key.der"));
        String pih = match(PIH, xml, "PIH");
        if (impl.equals("ours")) {
            if (op.equals("hash")) {
                System.out.println(Xml.computeInvoiceHash(xml));
            } else if (op.equals("sign")) {
                try (InvoiceSigner signer = InvoiceSigner.fromDer(cert, key)) {
                    System.out.println(signer.signXml(xml).length());
                }
            } else {
                System.out.println(oursValidate(xml, options(pih)));
            }
        } else if (op.equals("hash")) {
            System.out.println(new HashingGenerationServiceImpl().getInvoiceHash(xml));
        } else if (op.equals("sign")) {
            InvoiceSigningResult result = new SigningServiceImpl().signDocument(
                xml, officialKey(key), Base64.getEncoder().encodeToString(cert), "");
            System.out.println(result.getSingedXML().length());
        } else {
            System.out.println(officialValidate(new ValidationProcessorImpl(), xml));
        }
    }

    public static void main(String[] args) throws Exception {
        if (args[0].equals("cold")) {
            cold(args[1], args[2]);
            return;
        }
        Path root = fixtures();
        String kind = args[0];
        String impl = args[1];
        String op = args[2];
        Path dir = root.resolve("cases/" + kind + "-invoice");
        String xml = read(dir.resolve("input.xml"));
        String signed = read(dir.resolve("sdk-signed.xml"));
        String expected = match(HASH, read(dir.resolve("expected.json")), "expected hash");
        byte[] certDer = Files.readAllBytes(root.resolve("credentials/certificate.der"));
        byte[] keyDer = Files.readAllBytes(root.resolve("credentials/private-key.der"));
        String cert = Base64.getEncoder().encodeToString(certDer);
        PrivateKey key = officialKey(keyDer);
        String pih = match(PIH, xml, "PIH");
        ZatcaValidationOptions options = options(pih);

        try (InvoiceSigner signer = InvoiceSigner.fromDer(certDer, keyDer)) {
            HashingGenerationServiceImpl officialHash = new HashingGenerationServiceImpl();
            SigningServiceImpl officialSign = new SigningServiceImpl();
            ValidationProcessorImpl officialValidator = new ValidationProcessorImpl();
            Call call;
            if (impl.equals("ours")) {
                if (op.equals("hash")) {
                    call = () -> {
                        String hash = Xml.computeInvoiceHash(xml);
                        if (!hash.equals(expected)) {
                            throw new IllegalStateException("hash mismatch");
                        }
                        return hash;
                    };
                } else if (op.equals("sign")) {
                    call = () -> {
                        if (signer.signXml(xml).length() < xml.length()) {
                            throw new IllegalStateException("short signature output");
                        }
                        return "signed";
                    };
                } else {
                    call = () -> oursValidate(signed, options);
                }
            } else if (op.equals("hash")) {
                call = () -> {
                    String hash = officialHash.getInvoiceHash(xml);
                    if (!hash.equals(expected)) {
                        throw new IllegalStateException("official hash mismatch");
                    }
                    return hash;
                };
            } else if (op.equals("sign")) {
                call = () -> {
                    InvoiceSigningResult result = officialSign.signDocument(xml, key, cert, "");
                    if (result.getSingedXML() == null || result.getSingedXML().length() < xml.length()) {
                        throw new IllegalStateException("official sign failed");
                    }
                    return "signed";
                };
            } else {
                call = () -> officialValidate(officialValidator, signed);
            }

            long start = System.nanoTime();
            String result = call.run();
            double first = (System.nanoTime() - start) / 1e6;
            System.out.println("RESULT " + result);
            if (op.equals("sign")) {
                // Untimed: both signed outputs keep the expected hash and pass official validation.
                String official = officialSign.signDocument(xml, key, cert, "").getSingedXML();
                String ours = signer.signXml(xml);
                if (!Xml.computeInvoiceHash(official).equals(expected) || !Xml.computeInvoiceHash(ours).equals(expected)) {
                    throw new IllegalStateException("signed hash differs");
                }
                officialValidate(officialValidator, official);
                officialValidate(officialValidator, ours);
                System.out.println("PREFLIGHT both signed outputs pass official validation and preserve expected hash");
            }
            if (args.length > 3 && args[3].equals("probe")) {
                return;
            }
            // At least 15 calls, as in the C# harness, and 3 s so HotSpot's JIT settles.
            long warmup = System.nanoTime();
            for (int i = 0; i < 15 || System.nanoTime() - warmup < 3_000_000_000L; i++) {
                call.run();
            }
            start = System.nanoTime();
            call.run();
            double once = (System.nanoTime() - start) / 1e6;
            int n = Math.max(1, Math.min(1000, (int) (200 / Math.max(once, .01))));
            List<Double> times = new ArrayList<>();
            for (int round = 0; round < 7; round++) {
                System.gc();
                start = System.nanoTime();
                for (int i = 0; i < n; i++) {
                    call.run();
                }
                times.add((System.nanoTime() - start) / 1e6 / n);
            }
            List<Double> sorted = new ArrayList<>(times);
            Collections.sort(sorted);
            StringBuilder samples = new StringBuilder();
            for (double time : times) {
                samples.append(samples.length() == 0 ? "" : ",").append(String.format(Locale.ROOT, "%.6f", time));
            }
            System.out.println(String.format(Locale.ROOT,
                "{\"kind\":\"%s\",\"impl\":\"%s\",\"op\":\"%s\",\"first_ms\":%.6f,\"iterations\":%d,\"samples_ms\":[%s],\"median_ms\":%.6f}",
                kind, impl, op, first, n, samples, sorted.get(3)));
        }
    }
}
