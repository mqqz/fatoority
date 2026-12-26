import com.fatoora.*

// --8<-- [start:renew]
/** Returns the new credentials. Keep using [current] until then. */
fun renew(client: ZatcaClient, current: ProductionCsid, csr: Csr, otp: String,
          signSamples: (ComplianceCsid) -> List<SignedInvoice>): ProductionCsid =
    when (val outcome = client.renewCsid(current, csr, otp)) {
        is RenewalOutcome.Renewed -> outcome.credentials
        is RenewalOutcome.ComplianceRequired -> outcome.credentials.use { compliance ->
            for (invoice in signSamples(compliance)) {
                client.checkInvoiceCompliance(invoice, compliance).use { it.ensureAccepted() }
            }
            client.requestProductionCsid(compliance)
        }
    }
// --8<-- [end:renew]
