# Read the QR code

Source: https://docs.fatoority.com/kotlin/guides/qr/

Every signed invoice already contains its QR code, as text. Read the text and
give it to any QR library to draw the image.

You need [a project with the package installed](https://docs.fatoority.com/kotlin/#set-up-a-project) and
a signed invoice. Use [your own](https://docs.fatoority.com/kotlin/guides/invoice-signing/) or this sample:

```sh
curl -O https://docs.fatoority.com/assets/examples/signed.xml
```

Save this file, or [download it](https://docs.fatoority.com/assets/examples/kotlin/qr.kt):

```kotlin title="src/main/kotlin/Main.kt"
import com.fatoora.*
import java.io.File

fun main(args: Array<String>) {
    SignedInvoice.fromXml(File("signed.xml").readText()).use { invoice ->
        val payload = invoice.qrCode
        File("qr.txt").writeText(payload)
        println(payload)
    }
}

```

Run it:

```sh
gradle -q run
```

The program prints the text, which starts with `AQ` and looks like random letters, and saves it in
`qr.txt`.

## Draw the image

Pass the text to your QR library **as it is**. It is already encoded, so do not
decode it or encode it again.

With [ZXing](https://github.com/zxing/zxing), add `com.google.zxing:javase:3.5.3`:

```kotlin
import com.google.zxing.BarcodeFormat
import com.google.zxing.client.j2se.MatrixToImageWriter
import com.google.zxing.qrcode.QRCodeWriter
import java.io.File

fun main() {
    val text = File("qr.txt").readText().trim()
    val image = QRCodeWriter().encode(text, BarcodeFormat.QR_CODE, 400, 400)
    MatrixToImageWriter.writeToPath(image, "PNG", File("qr.png").toPath())
}
```

On Android, use `com.google.zxing:core` and draw the matrix on a `Bitmap`.

To see what is inside a code, paste the text into the
[QR code decoder](https://fatoority.com/tools/qr-decoder/). It runs in your browser and uploads nothing.

## Next

- [What the QR code contains](https://docs.fatoority.com/kotlin/reference/qr/)
- [Check the QR code and signature](https://docs.fatoority.com/kotlin/guides/validation/)
