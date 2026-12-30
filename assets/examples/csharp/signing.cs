using Fatoora;

using var signer = InvoiceSigner.FromPem(
    File.ReadAllText("certificate.pem"),
    File.ReadAllText("private-key.pem"));
string signed = signer.SignXml(File.ReadAllText("invoice.xml"));
File.WriteAllText("signed.xml", signed);
Console.WriteLine("Saved signed.xml");
