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
`qr.txt` now holds the text, which starts with `AQ` and looks like random letters.
{% else %}
The program prints the text and saves it in `qr.txt`. It starts with `AQ` and looks like random letters.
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

    Common choices are the `QRCoder` and `ZXing.Net` packages.

=== "Kotlin, Java"

    A common choice is ZXing (`com.google.zxing:core`).

=== "Dart"

    In Flutter, a common choice is `qr_flutter`: `QrImageView(data: payload)`. The
    [Flutter guide](flutter.md) uses it on a checkout screen.

=== "Rust"

    Common choices are the `qrcode` and `fast_qr` crates.

=== "C"

    A common choice is `libqrencode`.

=== "CLI"

    With [qrencode](https://fukuchi.org/works/qrencode/) installed:

    ```sh
    qrencode -o qr.png < qr.txt
    ```

{% if slug == "cli" %}
## Make a QR code without signing

`fatoora qr --invoice invoice.xml` creates the text for an unsigned invoice. It
has only the five basic fields, so it is not enough for a Phase 2 receipt.
{% endif %}

## Next

- [What the QR code contains](../reference/qr.md)
- [Check the QR code and signature](validation.md)
