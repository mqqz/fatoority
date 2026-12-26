import com.fatoora.*

// --8<-- [start:onboard]
fun onboard(client: ZatcaClient, csr: Csr, otp: String, samples: List<SignedInvoice>): ProductionCsid =
    client.requestComplianceCsid(csr, otp).use { compliance ->
        for (invoice in samples) {
            client.checkInvoiceCompliance(invoice, compliance).use { it.ensureAccepted() }
        }
        client.requestProductionCsid(compliance)
    }
// --8<-- [end:onboard]

// --8<-- [start:clear]
/** Returns the cleared XML, which is the invoice to give the buyer. */
fun clear(client: ZatcaClient, invoice: SignedInvoice, credentials: ProductionCsid): String =
    client.clearStandardInvoice(invoice, credentials, ClearanceMode.Enabled, "en").use { response ->
        response.ensureAccepted()
        checkNotNull(response.clearedInvoiceXml) {
            "ZATCA returned no cleared invoice: use the one stored the first time"
        }
    }
// --8<-- [end:clear]
