# Read the QR code

Source: https://docs.fatoority.com/java/guides/qr/

Every signed invoice already contains its QR code, as text. Read the text and
give it to any QR library to draw the image.

You need [a project with the package installed](https://docs.fatoority.com/java/#set-up-a-project) and
a signed invoice. Use [your own](https://docs.fatoority.com/java/guides/invoice-signing/) or this sample:

```sh
curl -O https://docs.fatoority.com/assets/examples/signed.xml
```

Save this file, or [download it](https://docs.fatoority.com/assets/examples/java/qr.java):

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
        try (SignedInvoice invoice =
                 SignedInvoice.fromXml(read("signed.xml"))) {
            String payload = invoice.getQrCode();
            write("qr.txt", payload);
            System.out.println(payload);
        }
    }
}

```

Run it:

```sh
mvn -q compile exec:java
```

The program prints the text, which starts with `AQ` and looks like random letters, and saves it in
`qr.txt`.

## Draw the image

Pass the text to your QR library **as it is**. It is already encoded, so do not
decode it or encode it again.

With [ZXing](https://github.com/zxing/zxing), add `com.google.zxing:javase:3.5.3`:

```java
import com.google.zxing.BarcodeFormat;
import com.google.zxing.client.j2se.MatrixToImageWriter;
import com.google.zxing.qrcode.QRCodeWriter;
import java.nio.file.*;

public class Main {
    public static void main(String[] args) throws Exception {
        byte[] bytes = Files.readAllBytes(Paths.get("qr.txt"));
        String text = new String(bytes).trim();
        MatrixToImageWriter.writeToPath(
            new QRCodeWriter().encode(text, BarcodeFormat.QR_CODE, 400, 400),
            "PNG", Paths.get("qr.png"));
    }
}
```

On Android, use `com.google.zxing:core` and draw the matrix on a `Bitmap`.

To see what is inside a code, paste the text into the
[QR code decoder](https://fatoority.com/tools/qr-decoder/). It runs in your browser and uploads nothing.

## Next

- [What the QR code contains](https://docs.fatoority.com/java/reference/qr/)
- [Check the QR code and signature](https://docs.fatoority.com/java/guides/validation/)
