using Fatoora;

static class Onboarding
{
    // --8<-- [start:onboard]
    static ProductionCsid Onboard(ZatcaClient client, Csr csr, SigningKey key, string otp, IEnumerable<FinalizedInvoice> samples)
    {
        using var compliance = client.RequestComplianceCsid(csr, otp);
        using var certificate = compliance.Certificate();
        using var signer = InvoiceSigner.Create(certificate, key);
        foreach (var sample in samples)
        {
            using var invoice = signer.Sign(sample);
            using var response = client.CheckInvoiceCompliance(invoice, compliance);
            response.EnsureAccepted();
        }
        return client.RequestProductionCsid(compliance);
    }
    // --8<-- [end:onboard]

    // --8<-- [start:signer]
    // Signs real invoices with the certificate in the final credentials.
    static InvoiceSigner CreateSigner(ProductionCsid credentials, SigningKey key)
    {
        using var certificate = credentials.Certificate();
        Console.WriteLine($"Renew before {certificate.NotAfter}");
        return InvoiceSigner.Create(certificate, key);
    }
    // --8<-- [end:signer]

    // --8<-- [start:clear]
    // Returns the cleared XML, which is the invoice to give the buyer.
    // Null means that ZATCA accepted the invoice, but did not return it. Look for the cleared
    // invoice in an earlier response. Do not give the buyer the XML you sent.
    // Any other problem throws.
    static string? Clear(ZatcaClient client, SignedInvoice invoice, ProductionCsid credentials)
    {
        using var response = client.ClearStandardInvoice(invoice, credentials, ClearanceMode.Enabled, "en");
        response.EnsureAccepted();
        if (response.ClearedInvoiceBase64 is null) return null;
        using var cleared = response.MatchClearedInvoice(invoice);
        return cleared.Xml;
    }
    // --8<-- [end:clear]

    // --8<-- [start:clear-or-report]
    // Clears a standard invoice, or reports the same one if ZATCA says that clearance is disabled.
    // Check the outcome of the response, and dispose it.
    static ValidationResponse ClearOrReport(ZatcaClient client, SignedInvoice invoice, ProductionCsid credentials)
    {
        try
        {
            return client.ClearStandardInvoice(invoice, credentials, ClearanceMode.Enabled, "en");
        }
        catch (ClearanceDisabledException)
        {
            return client.ReportStandardInvoice(invoice, credentials, "en");
        }
    }
    // --8<-- [end:clear-or-report]
}
