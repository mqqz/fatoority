using System;

namespace Fatoora;

#nullable enable

public partial class InvoiceSigner
{
    /// <summary>Signs at a time that you give, instead of the time of the system clock.</summary>
    /// <remarks>
    /// For an application that decides with another clock, such as its database, and for tests.
    /// It uses up the invoice, like <see cref="Sign"/>.
    /// </remarks>
    /// <param name="invoice">The invoice to sign.</param>
    /// <param name="signingTime">
    /// The certificate must be valid then, and it is the signing time in the invoice, which
    /// states it in UTC and whole seconds.
    /// </param>
    /// <exception cref="FatooraException">The certificate is not valid then, or as <see cref="Sign"/>.</exception>
    public SignedInvoice SignAt(FinalizedInvoice invoice, DateTimeOffset signingTime) =>
        SignAtText(invoice, FatooraTime.Format(signingTime));

    /// <summary>Signs invoice XML at a time that you give: see <see cref="SignAt"/>.</summary>
    /// <param name="xml">The unsigned invoice XML.</param>
    /// <param name="signingTime">The certificate must be valid then, and it is the signing time in the invoice.</param>
    /// <exception cref="FatooraException">The certificate is not valid then, or as <see cref="SignXml"/>.</exception>
    public string SignXmlAt(string xml, DateTimeOffset signingTime) =>
        SignXmlAtText(xml, FatooraTime.Format(signingTime));
}

public partial class FinalizedInvoice
{
    /// <summary>
    /// Prepares the invoice for a signature from your own signer, at a time that you give:
    /// see <see cref="InvoiceSigner.SignAt"/>.
    /// </summary>
    /// <param name="certificate">The certificate of the key that signs.</param>
    /// <param name="signingTime">The certificate must be valid then, and it is the signing time in the invoice.</param>
    /// <exception cref="FatooraException">The certificate is not valid then, or as <see cref="BeginSigning"/>.</exception>
    public PendingInvoiceSignature BeginSigningAt(Certificate certificate, DateTimeOffset signingTime) =>
        BeginSigningAtText(certificate, FatooraTime.Format(signingTime));
}

public partial class Xml
{
    /// <summary>
    /// Prepares invoice XML for a signature from your own signer, at a time that you give:
    /// see <see cref="InvoiceSigner.SignAt"/>.
    /// </summary>
    /// <param name="xml">The unsigned invoice XML.</param>
    /// <param name="certificate">The certificate of the key that signs.</param>
    /// <param name="signingTime">The certificate must be valid then, and it is the signing time in the invoice.</param>
    /// <exception cref="FatooraException">The certificate is not valid then, or as <see cref="BeginSigning"/>.</exception>
    public static PendingXmlSignature BeginSigningAt(string xml, Certificate certificate, DateTimeOffset signingTime) =>
        BeginSigningAtText(xml, certificate, FatooraTime.Format(signingTime));
}
