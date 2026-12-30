# Create a CSR and private key

Source: https://docs.fatoority.com/java/guides/csr/

A CSR introduces your device to ZATCA. You create it once per device, together
with the private key that will sign its invoices.

You need [a project with the package installed](https://docs.fatoority.com/java/#set-up-a-project) and
a file that describes the device. Start with the sample:

```sh
curl -O https://docs.fatoority.com/assets/examples/csr.properties
```

Save this file, or [download it](https://docs.fatoority.com/assets/examples/java/csr.java):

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
        try (CsrProperties properties =
                 CsrProperties.fromStr(read("csr.properties"));
             SigningKey key = SigningKey.generate();
             Csr csr = properties.build(key, Environment.NonProduction)) {
            write("csr.pem", csr.toPem());
            write("key.pem", key.toPem());
        }
        System.out.println("Saved csr.pem and key.pem");
    }
}

```

Run it:

```sh
mvn -q compile exec:java
```

You should see:

```text
Saved csr.pem and key.pem
```

**Keep `key.pem` secret**

Send ZATCA the CSR only. If you lose the key, you need a new CSR and a new
certificate.

## Describe your own device

| Property | Example | What it is |
| --- | --- | --- |
| `csr.common.name` | `TST-886431145-399999999900003` | A name for the device |
| `csr.serial.number` | `1-TST\|2-TST\|3-ed22f1d8-...` | Maker, model and serial number of your solution |
| `csr.organization.identifier` | `399999999900003` | Your VAT number |
| `csr.organization.unit.name` | `Riyadh Branch` | The branch |
| `csr.organization.name` | `Example Store LTD` | The legal name |
| `csr.country.name` | `SA` | The country |
| `csr.invoice.type` | `1100` | First digit: standard invoices. Second digit: simplified invoices. `1` means yes. |
| `csr.location.address` | `RRRD2929` | The branch address |
| `csr.industry.business.category` | `Retail` | Your line of business |

## Choose the environment

The example makes a CSR for the sandbox. Pass another
`Environment` for simulation or production. Use the same one for the API
client later.

## Next

- [Get credentials with the CSR](https://docs.fatoority.com/java/guides/api/#get-credentials)
- [Create a CSR for a key in an HSM or KMS](https://docs.fatoority.com/java/guides/external-signing/)
- [CSR reference](https://docs.fatoority.com/java/reference/csr/)
