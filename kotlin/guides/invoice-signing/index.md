# Sign an invoice

Source: https://docs.fatoority.com/kotlin/guides/invoice-signing/

Signing adds the signature, the invoice hash and the QR code to the XML.

You need [a project with the package installed](https://docs.fatoority.com/kotlin/#set-up-a-project) and
three files. These are public samples, for practice only:

```sh
curl -O https://docs.fatoority.com/assets/examples/invoice.xml
curl -O https://docs.fatoority.com/assets/examples/certificate.pem
curl -O https://docs.fatoority.com/assets/examples/private-key.pem
```

Save this file, or [download it](https://docs.fatoority.com/assets/examples/kotlin/signing.kt):

```kotlin title="src/main/kotlin/Main.kt"
import com.fatoora.*
import java.io.File

fun main(args: Array<String>) {
    InvoiceSigner.fromPem(
        File("certificate.pem").readText(),
        File("private-key.pem").readText(),
    ).use { signer ->
        val signed = signer.signXml(File("invoice.xml").readText())
        File("signed.xml").writeText(signed)
    }
    println("Saved signed.xml")
}

```

Run it:

```sh
gradle -q run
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
[CSR](https://docs.fatoority.com/kotlin/guides/csr/). It is part of your credentials, so you can
[create the signer from them](https://docs.fatoority.com/kotlin/guides/api/#use-the-certificate). If the key must stay in an HSM or a
cloud KMS, [sign with an external key](https://docs.fatoority.com/kotlin/guides/external-signing/).

## Next

- [Validate the signed invoice](https://docs.fatoority.com/kotlin/guides/validation/)
- [Read the QR code](https://docs.fatoority.com/kotlin/guides/qr/)
- [Signing reference](https://docs.fatoority.com/kotlin/reference/invoice-signing/)
