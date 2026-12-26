package com.fatoora

import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.util.concurrent.atomic.AtomicReference

/** Offloads a blocking call. Cancellation cannot interrupt an in-flight native call. */
internal suspend fun <T : NativeResource> nativeIO(block: () -> T): T = nativeIO({ it.close() }, block)

/** [nativeIO] for a result that is not itself a resource; [close] releases what it holds. */
internal suspend fun <T : Any> nativeIO(close: (T) -> Unit, block: () -> T): T {
    val returned = AtomicReference<T>()
    try {
        return withContext(Dispatchers.IO) { block().also { returned.set(it) } }
    } catch (cancelled: CancellationException) {
        // withContext can discard a completed result during dispatch back to the caller.
        returned.get()?.let(close)
        throw cancelled
    }
}

/** [ZatcaClient.send] without blocking the thread. */
suspend fun ZatcaClient.sendAsync(request: InvoiceRequest): ZatcaHttpResponse = nativeIO { send(request) }
/** [ZatcaClient.send] without blocking the thread. */
suspend fun ZatcaClient.sendAsync(request: ComplianceRequest): ZatcaHttpResponse = nativeIO { send(request) }
/** [ZatcaClient.send] without blocking the thread. */
suspend fun ZatcaClient.sendAsync(request: ProductionRequest): ZatcaHttpResponse = nativeIO { send(request) }
/** [ZatcaClient.send] without blocking the thread. */
suspend fun ZatcaClient.sendAsync(request: RenewalRequest): ZatcaHttpResponse = nativeIO { send(request) }
suspend fun ZatcaClient.requestComplianceCsidAsync(csr: Csr, otp: String): ComplianceCsid =
    nativeIO { requestComplianceCsid(csr, otp) }
suspend fun ZatcaClient.requestProductionCsidAsync(credentials: ComplianceCsid): ProductionCsid =
    nativeIO { requestProductionCsid(credentials) }
/** [ZatcaClient.renewCsid] without blocking the thread. */
suspend fun ZatcaClient.renewCsidAsync(credentials: ProductionCsid, csr: Csr, otp: String,
                                     acceptLanguage: String? = null): RenewalOutcome =
    nativeIO({ outcome ->
        when (outcome) {
            is RenewalOutcome.ComplianceRequired -> outcome.credentials.close()
            is RenewalOutcome.Renewed -> outcome.credentials.close()
        }
    }) { renewCsid(credentials, csr, otp, acceptLanguage) }
suspend fun ZatcaClient.checkInvoiceComplianceAsync(invoice: SignedInvoice, credentials: ComplianceCsid): ValidationResponse =
    nativeIO { checkInvoiceCompliance(invoice, credentials) }
/** [ZatcaClient.reportSimplifiedInvoice] without blocking the thread. */
suspend fun ZatcaClient.reportSimplifiedInvoiceAsync(invoice: SignedInvoice, credentials: ProductionCsid,
                                                    clearanceMode: ClearanceMode, acceptLanguage: String? = null): ValidationResponse =
    nativeIO { reportSimplifiedInvoice(invoice, credentials, clearanceMode, acceptLanguage) }
/** [ZatcaClient.clearStandardInvoice] without blocking the thread. */
suspend fun ZatcaClient.clearStandardInvoiceAsync(invoice: SignedInvoice, credentials: ProductionCsid,
                                                clearanceMode: ClearanceMode, acceptLanguage: String? = null): ValidationResponse =
    nativeIO { clearStandardInvoice(invoice, credentials, clearanceMode, acceptLanguage) }
/** [ZatcaClient.reportStandardInvoice] without blocking the thread. */
suspend fun ZatcaClient.reportStandardInvoiceAsync(invoice: SignedInvoice, credentials: ProductionCsid,
                                                 acceptLanguage: String? = null): ValidationResponse =
    nativeIO { reportStandardInvoice(invoice, credentials, acceptLanguage) }
