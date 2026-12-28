package com.fatoora.raw;
import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface ValidationResponseLib: Library {
    fun fatoora_ValidationResponse_destroy(handle: Pointer)
    fun fatoora_ValidationResponse_decode_response(operation: Int, status: FFIUint16, body: Slice): ResultPointerPointer
    fun fatoora_ValidationResponse_decode_http_response(operation: Int, response: Pointer): ResultPointerPointer
    fun fatoora_ValidationResponse_http_status(handle: Pointer): OptionFFIUint16
    fun fatoora_ValidationResponse_outcome(handle: Pointer): Int
    fun fatoora_ValidationResponse_should_resend_to_confirm(handle: Pointer): Byte
    fun fatoora_ValidationResponse_ensure_accepted(handle: Pointer): ResultUnitPointer
    fun fatoora_ValidationResponse_match_cleared_invoice(handle: Pointer, submitted: Pointer): ResultPointerPointer
    fun fatoora_ValidationResponse_cleared_invoice_xml_present(handle: Pointer): Byte
    fun fatoora_ValidationResponse_cleared_invoice_xml(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_ValidationResponse_validation_results(handle: Pointer): ResultPointerPointer
    fun fatoora_ValidationResponse_cleared_invoice_base64(handle: Pointer, write: Pointer): OptionUnit
    fun fatoora_ValidationResponse_reporting_status(handle: Pointer): OptionInt
    fun fatoora_ValidationResponse_reporting_status_raw(handle: Pointer, write: Pointer): OptionUnit
    fun fatoora_ValidationResponse_clearance_status(handle: Pointer): OptionInt
    fun fatoora_ValidationResponse_clearance_status_raw(handle: Pointer, write: Pointer): OptionUnit
    fun fatoora_ValidationResponse_qr_seller_status(handle: Pointer, write: Pointer): OptionUnit
    fun fatoora_ValidationResponse_qr_buyer_status(handle: Pointer, write: Pointer): OptionUnit
}

class ValidationResponse internal constructor (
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
            lib.fatoora_ValidationResponse_destroy(handle)
    }

    companion object {
        internal val libClass: Class<ValidationResponseLib> = ValidationResponseLib::class.java
        internal val lib: ValidationResponseLib = Native.load("fatoora_ffi", libClass)
        @JvmStatic

        /**
         * Decode the response to `operation` from its HTTP status and body, for example
         * one stored before a restart. The result is the same as from the client or the
         * prepared request. A status or operation inside the body is ignored. The body has to
         * be complete.
         */
        fun decodeResponse(operation: InvoiceOperation, status: UShort, body: UByteArray): Result<ValidationResponse> {
            val bodySliceMemory = PrimitiveArrayTools.borrow(body)

            val returnVal = lib.fatoora_ValidationResponse_decode_response(operation.toNative(), FFIUint16(status), bodySliceMemory.slice);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal
                    val returnOpaque = ValidationResponse(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    val selfEdges: List<Any> = listOf()
                    val handle = returnVal.getNativeErr()!!
                    val returnOpaque = BindingError(handle, selfEdges, true)
                    return returnOpaque.err()
                }
            } finally {
                bodySliceMemory.close()
            }
        }
        @JvmStatic

        /**
         * Decode the response to `operation`, also if its body is not complete, by the same
         * rules as the prepared request. An incomplete response is never accepted and never
         * a duplicate: it is a network error if the body matters, and otherwise the error of
         * its status.
         */
        fun decodeHttpResponse(operation: InvoiceOperation, response: ZatcaHttpResponse): Result<ValidationResponse> {

            val returnVal = lib.fatoora_ValidationResponse_decode_http_response(operation.toNative(), response.handle);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal
                val returnOpaque = ValidationResponse(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                val selfEdges: List<Any> = listOf()
                val handle = returnVal.getNativeErr()!!
                val returnOpaque = BindingError(handle, selfEdges, true)
                return returnOpaque.err()
            }
        }
    }

    fun httpStatus(): UShort? {

        val returnVal = lib.fatoora_ValidationResponse_http_status(handle);
        return returnVal.option()?.toUShort()
    }

    fun outcome(): InvoiceOutcome {

        val returnVal = lib.fatoora_ValidationResponse_outcome(handle);
        return (InvoiceOutcome.fromNative(returnVal))
    }

    /**
     * Whether ZATCA may have the reported or cleared invoice, and sending the same signed
     * XML again is the way to find out: the outcome is unknown. If the second answer is the
     * same, look into it yourself. ZATCA only recognises a duplicate for 24 hours. False
     * for a compliance check, which neither reports nor clears the invoice. The library
     * never sends anything again on its own.
     */
    fun shouldResendToConfirm(): Boolean {

        val returnVal = lib.fatoora_ValidationResponse_should_resend_to_confirm(handle);
        return (returnVal > 0)
    }

    fun ensureAccepted(): Result<Unit> {

        val returnVal = lib.fatoora_ValidationResponse_ensure_accepted(handle);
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
     * Get the cleared invoice, after checking that ZATCA accepted it and that it is the
     * submitted one.
     *
     * Null means that ZATCA accepted the invoice and did not return it. Look for the cleared
     * invoice in an earlier response, and do not give the buyer the XML that you submitted.
     *
     * Fails unless ZATCA accepted the clearance request, and the returned invoice has the
     * same UUID and invoice hash, a new signature, and a QR code that belongs to both. A
     * duplicate works too, and fails if its body cannot be read. An error of the details type
     * `api_cleared_invoice` does not mean that ZATCA rejected the invoice.
     */
    fun matchClearedInvoice(submitted: SignedInvoice): Result<ClearedInvoice?> {

        val returnVal = lib.fatoora_ValidationResponse_match_cleared_invoice(handle, submitted.handle);
        val nativeOkVal = returnVal.getNativeOk();
        if (returnVal.isOk == 1.toByte()) {
            val selfEdges: List<Any> = listOf()
            val handle = nativeOkVal ?: return Result.success(null)
            val returnOpaque = ClearedInvoice(handle, selfEdges, true)
            return returnOpaque.ok()
        } else {
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

    /**
     * Whether the response carries a cleared invoice, or one that cannot be read.
     */
    fun clearedInvoiceXmlPresent(): Boolean {

        val returnVal = lib.fatoora_ValidationResponse_cleared_invoice_xml_present(handle);
        return (returnVal > 0)
    }

    /**
     * The decoded cleared invoice, or null when the response has none.
     * Fails when the content is not base64-encoded UTF-8 text without NUL, or when the body
     * of a duplicate cannot be read.
     */
    fun clearedInvoiceXml(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_ValidationResponse_cleared_invoice_xml(handle, write);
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

    fun validationResults(): Result<ValidationResults> {

        val returnVal = lib.fatoora_ValidationResponse_validation_results(handle);
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {
            val selfEdges: List<Any> = listOf()
            val handle = nativeOkVal
            val returnOpaque = ValidationResults(handle, selfEdges, true)
            return returnOpaque.ok()
        } else {
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

    fun clearedInvoiceBase64(): String? {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_ValidationResponse_cleared_invoice_base64(handle, write);

        if (returnVal.option() == null) {
            DW.lib.diplomat_buffer_write_destroy(write)
            return null
        }

        val returnString = DW.writeToString(write)
        return returnString

    }

    /**
     * The parsed `reportingStatus`, or null when the response has none.
     */
    fun reportingStatus(): ReportingStatus? {

        val returnVal = lib.fatoora_ValidationResponse_reporting_status(handle);

        val intermediateOption = returnVal.option() ?: return null
        return ReportingStatus.fromNative(intermediateOption)
    }

    /**
     * The `reportingStatus` exactly as ZATCA sent it, or null when absent.
     */
    fun reportingStatusRaw(): String? {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_ValidationResponse_reporting_status_raw(handle, write);

        if (returnVal.option() == null) {
            DW.lib.diplomat_buffer_write_destroy(write)
            return null
        }

        val returnString = DW.writeToString(write)
        return returnString

    }

    /**
     * The parsed `clearanceStatus`, or null when the response has none.
     */
    fun clearanceStatus(): ClearanceStatus? {

        val returnVal = lib.fatoora_ValidationResponse_clearance_status(handle);

        val intermediateOption = returnVal.option() ?: return null
        return ClearanceStatus.fromNative(intermediateOption)
    }

    /**
     * The `clearanceStatus` exactly as ZATCA sent it, or null when absent.
     */
    fun clearanceStatusRaw(): String? {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_ValidationResponse_clearance_status_raw(handle, write);

        if (returnVal.option() == null) {
            DW.lib.diplomat_buffer_write_destroy(write)
            return null
        }

        val returnString = DW.writeToString(write)
        return returnString

    }

    fun qrSellerStatus(): String? {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_ValidationResponse_qr_seller_status(handle, write);

        if (returnVal.option() == null) {
            DW.lib.diplomat_buffer_write_destroy(write)
            return null
        }

        val returnString = DW.writeToString(write)
        return returnString

    }

    fun qrBuyerStatus(): String? {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_ValidationResponse_qr_buyer_status(handle, write);

        if (returnVal.option() == null) {
            DW.lib.diplomat_buffer_write_destroy(write)
            return null
        }

        val returnString = DW.writeToString(write)
        return returnString

    }

}
