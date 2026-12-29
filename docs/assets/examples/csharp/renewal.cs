using Fatoora;

static class Renewal
{
    // --8<-- [start:renew]
    /// <summary>Returns the new credentials. Keep using
    /// <paramref name="current"/> until then.</summary>
    static ProductionCsid Renew(ZatcaClient client, ProductionCsid current, Csr csr, string otp,
        Func<ComplianceCsid, IEnumerable<SignedInvoice>> signSamples)
    {
        switch (client.RenewCsid(current, csr, otp, null))
        {
            case RenewalOutcome.Renewed(var credentials):
                return credentials;
            case RenewalOutcome.ComplianceRequired(var compliance):
                using (compliance)
                {
                    foreach (var invoice in signSamples(compliance))
                    {
                        using var response = client.CheckInvoiceCompliance(invoice, compliance);
                        response.EnsureAccepted();
                    }
                    return client.RequestProductionCsid(compliance);
                }
            default:
                throw new InvalidOperationException("Unknown renewal outcome");
        }
    }
    // --8<-- [end:renew]
}
