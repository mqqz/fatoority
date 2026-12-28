using Fatoora;

using var signer = InvoiceSigner.FromPem(File.ReadAllText("certificate.pem"), File.ReadAllText("private-key.pem"));
File.WriteAllText("signed.xml", signer.SignXml(File.ReadAllText("invoice.xml")));
Console.WriteLine("Saved signed.xml");
