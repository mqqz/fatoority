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
    static String clear(ZatcaClient client, SignedInvoice invoice, ProductionCsid credentials) {
        try (ValidationResponse response =
                 client.clearStandardInvoice(invoice, credentials, ClearanceMode.Enabled, "en")) {
            response.ensureAccepted();
            String cleared = response.getClearedInvoiceXml();
            if (cleared == null) {
                throw new IllegalStateException("ZATCA returned no cleared invoice: use the one stored the first time");
            }
            return cleared;
        }
    }
    // --8<-- [end:clear]
}
