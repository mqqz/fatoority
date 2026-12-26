import com.fatoora.*;
import java.util.List;
import java.util.function.Function;

class Renewal {
    // --8<-- [start:renew]
    /** Returns the new credentials. Keep using {@code current} until then. */
    static ProductionCsid renew(ZatcaClient client, ProductionCsid current, Csr csr, String otp,
                                Function<ComplianceCsid, List<SignedInvoice>> signSamples) {
        RenewalOutcome outcome = client.renewCsid(current, csr, otp);
        if (outcome instanceof RenewalOutcome.Renewed) {
            return ((RenewalOutcome.Renewed) outcome).getCredentials();
        }
        try (ComplianceCsid compliance = ((RenewalOutcome.ComplianceRequired) outcome).getCredentials()) {
            for (SignedInvoice invoice : signSamples.apply(compliance)) {
                try (ValidationResponse response = client.checkInvoiceCompliance(invoice, compliance)) {
                    response.ensureAccepted();
                }
            }
            return client.requestProductionCsid(compliance);
        }
    }
    // --8<-- [end:renew]
}
