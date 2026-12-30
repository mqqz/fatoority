# Read the QR code

Source: https://docs.fatoority.com/csharp/guides/qr/

Every signed invoice already contains its QR code, as text. Read the text and
give it to any QR library to draw the image.

You need [a project with the package installed](https://docs.fatoority.com/csharp/#set-up-a-project) and
a signed invoice. Use [your own](https://docs.fatoority.com/csharp/guides/invoice-signing/) or this sample:

```sh
curl -O https://docs.fatoority.com/assets/examples/signed.xml
```

Save this file, or [download it](https://docs.fatoority.com/assets/examples/csharp/qr.cs):

```csharp title="Program.cs"
using Fatoora;

using var invoice = SignedInvoice.FromXml(File.ReadAllText("signed.xml"));
string payload = invoice.QrCode;
File.WriteAllText("qr.txt", payload);
Console.WriteLine(payload);

```

Run it:

```sh
dotnet run
```

The program prints the text, which starts with `AQ` and looks like random letters, and saves it in
`qr.txt`.

## Draw the image

Pass the text to your QR library **as it is**. It is already encoded, so do not
decode it or encode it again.

```sh
dotnet add package QRCoder
```

```csharp
using QRCoder;

byte[] png = PngByteQRCodeHelper.GetQRCode(
    File.ReadAllText("qr.txt").Trim(), QRCodeGenerator.ECCLevel.M, 10);
File.WriteAllBytes("qr.png", png);
```

To see what is inside a code, paste the text into the
[QR code decoder](https://fatoority.com/tools/qr-decoder/). It runs in your browser and uploads nothing.

## Next

- [What the QR code contains](https://docs.fatoority.com/csharp/reference/qr/)
- [Check the QR code and signature](https://docs.fatoority.com/csharp/guides/validation/)
