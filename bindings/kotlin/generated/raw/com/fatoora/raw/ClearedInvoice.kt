package com.fatoora.raw;
import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface ClearedInvoiceLib: Library {
    fun fatoora_ClearedInvoice_destroy(handle: Pointer)
    fun fatoora_ClearedInvoice_xml(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_ClearedInvoice_uuid(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_ClearedInvoice_invoice_hash(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_ClearedInvoice_qr_code(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_ClearedInvoice_verify_signature(handle: Pointer): ResultUnitPointer
    fun fatoora_ClearedInvoice_signer_certificate(handle: Pointer): ResultPointerPointer
}
/**
 * The invoice that ZATCA returned for a clearance request, matched with the submitted
 * one: the same content, with a new signature and QR code. Give the buyer this one.
 *
 * It is not proven to come from ZATCA, and matching does not check the new signature.
 */
class ClearedInvoice internal constructor (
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
            lib.fatoora_ClearedInvoice_destroy(handle)
    }

    companion object {
        internal val libClass: Class<ClearedInvoiceLib> = ClearedInvoiceLib::class.java
        internal val lib: ClearedInvoiceLib = Native.load("fatoora_ffi", libClass)
    }

    /**
     * The exact XML that ZATCA returned. Store it without changes.
     */
    fun xml(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_ClearedInvoice_xml(handle, write);
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {

            val returnString = DW.writeToString(write)
            return returnString.ok()
        } else {
            DW.lib.diplomat_buffer_write_destroy(write)
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

    /**
     * The UUID, the same as in the submitted invoice.
     */
    fun uuid(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_ClearedInvoice_uuid(handle, write);
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {

            val returnString = DW.writeToString(write)
            return returnString.ok()
        } else {
            DW.lib.diplomat_buffer_write_destroy(write)
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

    /**
     * The invoice hash of the returned XML, the same as of the submitted invoice.
     */
    fun invoiceHash(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_ClearedInvoice_invoice_hash(handle, write);
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {

            val returnString = DW.writeToString(write)
            return returnString.ok()
        } else {
            DW.lib.diplomat_buffer_write_destroy(write)
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

    /**
     * The QR code to print on the invoice, in Base64.
     */
    fun qrCode(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_ClearedInvoice_qr_code(handle, write);
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {

            val returnString = DW.writeToString(write)
            return returnString.ok()
        } else {
            DW.lib.diplomat_buffer_write_destroy(write)
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

    /**
     * Verify the new signature with the certificate inside the XML.
     *
     * Success does not mean that the certificate is from ZATCA: its issuer, expiry and
     * revocation are not checked. This always fails for an invoice from the developer
     * sandbox, whose sample certificate does not belong to the signature.
     */
    fun verifySignature(): Result<Unit> {

        val returnVal = lib.fatoora_ClearedInvoice_verify_signature(handle);
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {
            return Unit.ok()
        } else {
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

    /**
     * The certificate that is next to the new signature in the XML, to record who signed
     * or to notice that the key changed. It is read and not checked: `verify_signature`
     * says whether its key made the signature, and nothing says that it is ZATCA's.
     * Compare `public_key_spki_der` of the certificates: the simulation signs with a
     * P-256 key, for which `public_key` is an error. An error if the XML does not have
     * exactly one certificate that can be read.
     */
    fun signerCertificate(): Result<Certificate> {

        val returnVal = lib.fatoora_ClearedInvoice_signer_certificate(handle);
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {
            val selfEdges: List<Any> = listOf()
            val handle = nativeOkVal
            val returnOpaque = Certificate(handle, selfEdges, true)
            return returnOpaque.ok()
        } else {
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

}
