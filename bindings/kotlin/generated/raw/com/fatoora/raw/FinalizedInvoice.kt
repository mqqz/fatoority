package com.fatoora.raw;
import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface FinalizedInvoiceLib: Library {
    fun fatoora_FinalizedInvoice_destroy(handle: Pointer)
    fun fatoora_FinalizedInvoice_from_xml(value: Slice): ResultPointerPointer
    fun fatoora_FinalizedInvoice_from_file(value: Slice): ResultPointerPointer
    fun fatoora_FinalizedInvoice_data(handle: Pointer): ResultPointerPointer
    fun fatoora_FinalizedInvoice_totals(handle: Pointer): ResultPointerPointer
    fun fatoora_FinalizedInvoice_ensure_chain_position(handle: Pointer, position: Pointer): ResultUnitPointer
    fun fatoora_FinalizedInvoice_compute_invoice_hash(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_FinalizedInvoice_hash(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_FinalizedInvoice_xml(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_FinalizedInvoice_begin_signing(handle: Pointer, certificate: Pointer): ResultPointerPointer
    fun fatoora_FinalizedInvoice_begin_signing_at(handle: Pointer, certificate: Pointer, signingTime: Slice): ResultPointerPointer
}

class FinalizedInvoice internal constructor (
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
            lib.fatoora_FinalizedInvoice_destroy(handle)
    }

    companion object {
        internal val libClass: Class<FinalizedInvoiceLib> = FinalizedInvoiceLib::class.java
        internal val lib: FinalizedInvoiceLib = Native.load("fatoora_ffi", libClass)
        @JvmStatic

        fun fromXml(value: String): Result<FinalizedInvoice> {
            val valueSliceMemory = PrimitiveArrayTools.borrowUtf8(value)

            val returnVal = lib.fatoora_FinalizedInvoice_from_xml(valueSliceMemory.slice);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal
                    val returnOpaque = FinalizedInvoice(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    val selfEdges: List<Any> = listOf()
                    val handle = returnVal.getNativeErr()!!
                    val returnOpaque = BindingError(handle, selfEdges, true)
                    return returnOpaque.err()
                }
            } finally {
                valueSliceMemory.close()
            }
        }
        @JvmStatic

        fun fromFile(value: String): Result<FinalizedInvoice> {
            val valueSliceMemory = PrimitiveArrayTools.borrowUtf8(value)

            val returnVal = lib.fatoora_FinalizedInvoice_from_file(valueSliceMemory.slice);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal
                    val returnOpaque = FinalizedInvoice(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    val selfEdges: List<Any> = listOf()
                    val handle = returnVal.getNativeErr()!!
                    val returnOpaque = BindingError(handle, selfEdges, true)
                    return returnOpaque.err()
                }
            } finally {
                valueSliceMemory.close()
            }
        }
    }

    fun data(): Result<InvoiceData> {

        val returnVal = lib.fatoora_FinalizedInvoice_data(handle);
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {
            val selfEdges: List<Any> = listOf()
            val handle = nativeOkVal
            val returnOpaque = InvoiceData(handle, selfEdges, true)
            return returnOpaque.ok()
        } else {
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

    fun totals(): Result<InvoiceTotals> {

        val returnVal = lib.fatoora_FinalizedInvoice_totals(handle);
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {
            val selfEdges: List<Any> = listOf()
            val handle = nativeOkVal
            val returnOpaque = InvoiceTotals(handle, selfEdges, true)
            return returnOpaque.ok()
        } else {
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

    /**
     * Fail unless the invoice has the position's counter and previous hash.
     *
     * The error has an issue for each value that differs. Nothing else is checked.
     */
    fun ensureChainPosition(position: ChainPosition): Result<Unit> {

        val returnVal = lib.fatoora_FinalizedInvoice_ensure_chain_position(handle, position.handle);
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
     * The Base64 invoice hash of this invoice's XML, calculated on each call. Signing does
     * not change it. For an invoice read from XML, this is the hash of the XML written
     * again, which can differ from the hash of the source text.
     */
    fun computeInvoiceHash(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_FinalizedInvoice_compute_invoice_hash(handle, write);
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
     * Deprecated: the former name of `compute_invoice_hash`.
     */
    fun hash(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_FinalizedInvoice_hash(handle, write);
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

    fun xml(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_FinalizedInvoice_xml(handle, write);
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
     * Prepare the invoice for an external signer (HSM, KMS, ...). The invoice stays usable.
     */
    fun beginSigning(certificate: Certificate): Result<PendingInvoiceSignature> {

        val returnVal = lib.fatoora_FinalizedInvoice_begin_signing(handle, certificate.handle);
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {
            val selfEdges: List<Any> = listOf()
            val handle = nativeOkVal
            val returnOpaque = PendingInvoiceSignature(handle, selfEdges, true)
            return returnOpaque.ok()
        } else {
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

    /**
     * `begin_signing` at a time that you give (RFC 3339) instead of the time of the system
     * clock. The certificate must be valid at that time, and it is the signing time in
     * the invoice. For an application that decides with another clock, such as its
     * database, and for tests. JavaScript's `begin_signing` passes the time of the host,
     * because WASM has no clock.
     */
    fun beginSigningAt(certificate: Certificate, signingTime: String): Result<PendingInvoiceSignature> {
        val signingTimeSliceMemory = PrimitiveArrayTools.borrowUtf8(signingTime)

        val returnVal = lib.fatoora_FinalizedInvoice_begin_signing_at(handle, certificate.handle, signingTimeSliceMemory.slice);
        try {
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal
                val returnOpaque = PendingInvoiceSignature(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                val selfEdges: List<Any> = listOf()
                val handle = returnVal.getNativeErr()!!
                val returnOpaque = BindingError(handle, selfEdges, true)
                return returnOpaque.err()
            }
        } finally {
            signingTimeSliceMemory.close()
        }
    }

}
