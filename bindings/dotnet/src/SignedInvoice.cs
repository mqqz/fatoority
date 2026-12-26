using System;
using System.Globalization;

namespace Fatoora;

#nullable enable

public partial class SignedInvoice
{
    /// <summary>Checks the invoice strictly, as the last step before you issue and send it.</summary>
    /// <remarks>
    /// Runs every stage of the local ZATCA profile that applies, and checks that the invoice has the
    /// counter and previous hash of <paramref name="position"/>, and that the signing certificate has
    /// the VAT number of the seller (the buyer, if self-billed), permits this type of invoice and is
    /// within its validity period. A certificate that states no VAT number or no invoice types gives a
    /// warning. Success does not mean that ZATCA accepts the invoice.
    /// </remarks>
    /// <param name="position">The chain position the invoice must have.</param>
    /// <param name="evaluatedAt">The time for the time-dependent rules and the certificate; now if null.</param>
    /// <exception cref="IssuanceValidationException">A check found an error. It has every finding and the report.</exception>
    /// <exception cref="FatooraException">Validation could not be completed.</exception>
    public LocallyValidatedInvoice ValidateForIssuance(ChainPosition position, DateTimeOffset? evaluatedAt = null) =>
        ValidateForIssuanceAt(position, evaluatedAt?.ToString("yyyy-MM-dd'T'HH:mm:ss.fffffffzzz", CultureInfo.InvariantCulture));
}
