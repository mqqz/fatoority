---
title: "ZATCA Invoice QR Code{{ in_language }}"
description: Get the ZATCA QR code from a signed invoice in {{ language }} and draw it on a receipt.
---

# Read the QR code

Every signed invoice already contains its QR code, as text. Read the text and
give it to any QR library to draw the image.

You need [{{ "the command line installed" if slug == "cli" else "a project with the package installed" }}](../index.md#set-up-a-project) and
a signed invoice. Use [your own](invoice-signing.md) or this sample:

=== "CLI"

    {{ files("signed.xml", "invoice.xml") }}

    ```sh
    fatoora qr-read --invoice signed.xml > qr.txt
    ```

=== "Other languages"

    {{ files("signed.xml") }}

    {{ example("qr") }}

{% if slug == "cli" %}
`qr.txt` now holds the text. It starts with `AQ` and looks like random letters.
{% else %}
The program prints the text, which starts with `AQ` and looks like random letters, and saves it in
`qr.txt`.
{% endif %}

## Draw the image

Pass the text to your QR library **as it is**. It is already encoded, so do not
decode it or encode it again.

=== "Python"

    ```sh
    pip install "qrcode[pil]"
    ```

    ```python
    import qrcode

    qrcode.make(open("qr.txt").read().strip()).save("qr.png")
    ```

=== "JavaScript"

    ```sh
    npm install qrcode
    ```

    ```js
    import { readFileSync } from 'node:fs';
    import QRCode from 'qrcode';

    await QRCode.toFile('qr.png', readFileSync('qr.txt', 'utf8').trim());
    ```

=== "C#"

    ```sh
    dotnet add package QRCoder
    ```

    ```csharp
    using QRCoder;

    byte[] png = PngByteQRCodeHelper.GetQRCode(
        File.ReadAllText("qr.txt").Trim(), QRCodeGenerator.ECCLevel.M, 10);
    File.WriteAllBytes("qr.png", png);
    ```

=== "Kotlin"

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

=== "Java"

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

=== "Dart"

    In Flutter, a common choice is `qr_flutter`: `QrImageView(data: payload)`. The
    [Flutter guide](flutter.md) uses it on a checkout screen.

=== "Rust"

    ```sh
    cargo add fast_qr --features svg
    ```

    ```rust
    use fast_qr::QRBuilder;
    use fast_qr::convert::svg::SvgBuilder;

    fn main() -> Result<(), Box<dyn std::error::Error>> {
        let text = std::fs::read_to_string("qr.txt")?;
        let code = QRBuilder::new(text.trim()).build()?;
        std::fs::write("qr.svg", SvgBuilder::default().to_str(&code))?;
        Ok(())
    }
    ```

=== "C"

    A common choice is [libqrencode](https://fukuchi.org/works/qrencode/). Its
    `QRcode_encodeString` takes the text and gives you the modules to print. To make an image
    from the command line: `qrencode -o qr.png < qr.txt`.

=== "CLI"

    With [qrencode](https://fukuchi.org/works/qrencode/) installed:

    ```sh
    qrencode -o qr.png < qr.txt
    ```

To see what is inside a code, paste the text into the
[QR code decoder](https://fatoority.com/tools/qr-decoder/). It runs in your browser and uploads nothing.

{% if slug == "cli" %}
## Make a QR code without signing

`fatoora qr --invoice invoice.xml` creates the text for an unsigned invoice. It
has only the five basic fields, so it is not enough for a Phase 2 receipt.
{% endif %}

## Next

- [What the QR code contains](../reference/qr.md)
- [Check the QR code and signature](validation.md)
