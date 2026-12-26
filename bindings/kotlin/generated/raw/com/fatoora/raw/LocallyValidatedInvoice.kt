package com.fatoora.raw;
import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface LocallyValidatedInvoiceLib: Library {
    fun fatoora_LocallyValidatedInvoice_destroy(handle: Pointer)
    fun fatoora_LocallyValidatedInvoice_invoice(handle: Pointer): Pointer
    fun fatoora_LocallyValidatedInvoice_report(handle: Pointer): Pointer
    fun fatoora_LocallyValidatedInvoice_warnings_len(handle: Pointer): FFISizet
    fun fatoora_LocallyValidatedInvoice_warning(handle: Pointer, index: FFISizet): ResultPointerPointer
}
/**
 * A signed invoice that passed the local checks before issuance, with its evidence.
 *
 * Only that validation creates one; it cannot be built from a report. It does not mean
 * that ZATCA accepted or cleared the invoice, that the certificate is trusted or not
 * revoked, or that no other invoice took the same chain position.
 */
class LocallyValidatedInvoice internal constructor (
    internal val handle: Pointer,
    // These ensure that anything that is borrowed is kept alive and not cleaned
    // up by the garbage collector.
    internal val selfEdges: List<Any>,
    @Volatile
    internal var owned: Boolean,
)  {

    init {
        if (this.owned) {
            this.registerFinalizer()
        }
    }
    private fun registerFinalizer() {
        this.owned = true
    }

    @Override
    @SuppressWarnings("Finalize")
    fun finalize() {
        if (owned)
            lib.fatoora_LocallyValidatedInvoice_destroy(handle)
    }

    companion object {
        internal val libClass: Class<LocallyValidatedInvoiceLib> = LocallyValidatedInvoiceLib::class.java
        internal val lib: LocallyValidatedInvoiceLib = Native.load("fatoora_ffi", libClass)
    }

    /**
     * The invoice that was checked, with exactly the same XML.
     */
    fun invoice(): SignedInvoice {

        val returnVal = lib.fatoora_LocallyValidatedInvoice_invoice(handle);
        val selfEdges: List<Any> = listOf()
        val handle = returnVal
        val returnOpaque = SignedInvoice(handle, selfEdges, true)
        return returnOpaque
    }

    /**
     * The report of the ZATCA profile, which is always valid here. It has the profile and
     * the evaluation time.
     */
    fun report(): ZatcaValidationReport {

        val returnVal = lib.fatoora_LocallyValidatedInvoice_report(handle);
        val selfEdges: List<Any> = listOf()
        val handle = returnVal
        val returnOpaque = ZatcaValidationReport(handle, selfEdges, true)
        return returnOpaque
    }

    fun warningsLen(): ULong {

        val returnVal = lib.fatoora_LocallyValidatedInvoice_warnings_len(handle);
        return (returnVal.toULong())
    }

    /**
     * The warning at `index`: those of the report, then those about the certificate.
     */
    fun warning(index: ULong): Result<ZatcaFinding> {

        val returnVal = lib.fatoora_LocallyValidatedInvoice_warning(handle, FFISizet(index));
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {
            val selfEdges: List<Any> = listOf()
            val handle = nativeOkVal
            val returnOpaque = ZatcaFinding(handle, selfEdges, true)
            return returnOpaque.ok()
        } else {
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

}
