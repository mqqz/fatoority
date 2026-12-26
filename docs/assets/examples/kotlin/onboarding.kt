import com.fatoora.*

// --8<-- [start:onboard]
fun onboard(client: ZatcaClient, csr: Csr, key: SigningKey, otp: String, samples: List<FinalizedInvoice>): ProductionCsid =
    client.requestComplianceCsid(csr, otp).use { compliance ->
        compliance.certificate().use { InvoiceSigner.create(it, key) }.use { signer ->
            for (sample in samples) {
                signer.sign(sample).use { invoice ->
                    client.checkInvoiceCompliance(invoice, compliance).use { it.ensureAccepted() }
                }
            }
        }
        client.requestProductionCsid(compliance)
    }
// --8<-- [end:onboard]

// --8<-- [start:signer]
/** Signs real invoices with the certificate in the final credentials. */
fun createSigner(credentials: ProductionCsid, key: SigningKey): InvoiceSigner =
    credentials.certificate().use { certificate ->
        println("Renew before ${certificate.notAfter}")
        InvoiceSigner.create(certificate, key)
    }
// --8<-- [end:signer]

// --8<-- [start:clear]
/**
 * Returns the cleared XML, which is the invoice to give the buyer.
 * Null means that ZATCA accepted the invoice, but did not return it. Look for the cleared
 * invoice in an earlier response. Do not give the buyer the XML you sent.
 * Any other problem throws.
 */
fun clear(client: ZatcaClient, invoice: SignedInvoice, credentials: ProductionCsid): String? =
    client.clearStandardInvoice(invoice, credentials, ClearanceMode.Enabled, "en").use { response ->
        response.ensureAccepted()
        if (response.clearedInvoiceBase64 == null) null
        else response.matchClearedInvoice(invoice).use { it.xml }
    }
// --8<-- [end:clear]

// --8<-- [start:clear-or-report]
/**
 * Clears a standard invoice, or reports the same one if ZATCA says that clearance is disabled.
 * Check the outcome of the response, and close it.
 */
fun clearOrReport(client: ZatcaClient, invoice: SignedInvoice, credentials: ProductionCsid): ValidationResponse =
    try {
        client.clearStandardInvoice(invoice, credentials, ClearanceMode.Enabled, "en")
    } catch (_: ClearanceDisabledException) {
        client.reportStandardInvoice(invoice, credentials, "en")
    }
// --8<-- [end:clear-or-report]
