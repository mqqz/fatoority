using Fatoora;

static class Onboarding
{
    // --8<-- [start:onboard]
    static ProductionCsid Onboard(ZatcaClient client, Csr csr, string otp, IEnumerable<SignedInvoice> samples)
    {
        using var compliance = client.RequestComplianceCsid(csr, otp);
        foreach (var invoice in samples)
        {
            using var response = client.CheckInvoiceCompliance(invoice, compliance);
            response.EnsureAccepted();
        }
        return client.RequestProductionCsid(compliance);
    }
    // --8<-- [end:onboard]

    // --8<-- [start:clear]
    // Returns the cleared XML, which is the invoice to give the buyer.
    static string Clear(ZatcaClient client, SignedInvoice invoice, ProductionCsid credentials)
    {
        using var response = client.ClearStandardInvoice(invoice, credentials, ClearanceMode.Enabled, "en");
        response.EnsureAccepted();
        return response.ClearedInvoiceXml
            ?? throw new InvalidOperationException("ZATCA returned no cleared invoice: use the one stored the first time");
    }
    // --8<-- [end:clear]
}
