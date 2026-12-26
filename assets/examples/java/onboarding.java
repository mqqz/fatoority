import com.fatoora.*;
import java.util.List;

class Onboarding {
    // --8<-- [start:onboard]
    static ProductionCsid onboard(ZatcaClient client, Csr csr, String otp, List<SignedInvoice> samples) {
        try (ComplianceCsid compliance = client.requestComplianceCsid(csr, otp)) {
            for (SignedInvoice invoice : samples) {
                try (ValidationResponse response = client.checkInvoiceCompliance(invoice, compliance)) {
                    response.ensureAccepted();
                }
            }
            return client.requestProductionCsid(compliance);
        }
    }
    // --8<-- [end:onboard]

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
