import com.fatoora.*;
import java.util.List;

class Onboarding {
    // --8<-- [start:onboard]
    static ProductionCsid onboard(ZatcaClient client, Csr csr, SigningKey key, String otp, List<FinalizedInvoice> samples) {
        try (ComplianceCsid compliance = client.requestComplianceCsid(csr, otp);
             Certificate certificate = compliance.certificate();
             InvoiceSigner signer = InvoiceSigner.create(certificate, key)) {
            for (FinalizedInvoice sample : samples) {
                try (SignedInvoice invoice = signer.sign(sample);
                     ValidationResponse response = client.checkInvoiceCompliance(invoice, compliance)) {
                    response.ensureAccepted();
                }
            }
            return client.requestProductionCsid(compliance);
        }
    }
    // --8<-- [end:onboard]

    // --8<-- [start:signer]
    // Signs real invoices with the certificate in the final credentials.
    static InvoiceSigner createSigner(ProductionCsid credentials, SigningKey key) {
        try (Certificate certificate = credentials.certificate()) {
            System.out.println("Renew before " + certificate.getNotAfter());
            return InvoiceSigner.create(certificate, key);
        }
    }
    // --8<-- [end:signer]

    // --8<-- [start:clear]
    // Returns the cleared XML, which is the invoice to give the buyer.
    // Null means that ZATCA accepted the invoice, but did not return it. Look for the cleared
    // invoice in an earlier response. Do not give the buyer the XML you sent.
    // Any other problem throws.
    static String clear(ZatcaClient client, SignedInvoice invoice, ProductionCsid credentials) {
        try (ValidationResponse response =
                 client.clearStandardInvoice(invoice, credentials, ClearanceMode.Enabled, "en")) {
            response.ensureAccepted();
            if (response.getClearedInvoiceBase64() == null) return null;
            try (ClearedInvoice cleared = response.matchClearedInvoice(invoice)) {
                return cleared.getXml();
            }
        }
    }
    // --8<-- [end:clear]

    // --8<-- [start:clear-or-report]
    // Clears a standard invoice, or reports the same one if ZATCA says that clearance is disabled.
    // Check the outcome of the response, and close it.
    static ValidationResponse clearOrReport(ZatcaClient client, SignedInvoice invoice, ProductionCsid credentials) {
        try {
            return client.clearStandardInvoice(invoice, credentials, ClearanceMode.Enabled, "en");
        } catch (ClearanceDisabledException error) {
            return client.reportStandardInvoice(invoice, credentials, "en");
        }
    }
    // --8<-- [end:clear-or-report]
}
