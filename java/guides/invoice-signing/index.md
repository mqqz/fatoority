# Sign an invoice

Source: https://docs.fatoority.com/java/guides/invoice-signing/

Signing adds the signature, the invoice hash and the QR code to the XML.

You need [a project with the package installed](https://docs.fatoority.com/java/#set-up-a-project) and
three files. These are public samples, for practice only:

```sh
curl -O https://docs.fatoority.com/assets/examples/invoice.xml
curl -O https://docs.fatoority.com/assets/examples/certificate.pem
curl -O https://docs.fatoority.com/assets/examples/private-key.pem
```

Save this file, or [download it](https://docs.fatoority.com/assets/examples/java/signing.java):

```java title="src/main/java/Main.java"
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

```

Run it:

```sh
mvn -q compile exec:java
```

You should see:

```text
Saved signed.xml
```

An invoice that you just built needs no XML first: sign it with `signer.sign(invoice)`. That uses it up, so
read what you need from it before.

**Keep the signed XML as it is**

Store and send exactly this text. Reformatting it breaks the signature.

## Use your own certificate

The certificate comes from ZATCA, issued for the private key you made with your
[CSR](https://docs.fatoority.com/java/guides/csr/). It is part of your credentials, so you can
[create the signer from them](https://docs.fatoority.com/java/guides/api/#use-the-certificate). If the key must stay in an HSM or a
cloud KMS, [sign with an external key](https://docs.fatoority.com/java/guides/external-signing/).

## Next

- [Validate the signed invoice](https://docs.fatoority.com/java/guides/validation/)
- [Read the QR code](https://docs.fatoority.com/java/guides/qr/)
- [Signing reference](https://docs.fatoority.com/java/reference/invoice-signing/)
