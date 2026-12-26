package com.fatoora.raw;
import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface ChainPositionLib: Library {
    fun fatoora_ChainPosition_destroy(handle: Pointer)
    fun fatoora_ChainPosition_first(): Pointer
    fun fatoora_ChainPosition_after(previousCounter: FFIUint64, previousHash: Slice): ResultPointerPointer
    fun fatoora_ChainPosition_after_invoice(previous: Pointer): ResultPointerPointer
    fun fatoora_ChainPosition_invoice_counter(handle: Pointer): FFIUint64
    fun fatoora_ChainPosition_previous_invoice_hash(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_ChainPosition_check_finalized(handle: Pointer, invoice: Pointer): ResultUnitPointer
    fun fatoora_ChainPosition_check_signed(handle: Pointer, invoice: Pointer): ResultUnitPointer
}
/**
 * The invoice counter and previous invoice hash that an invoice must have.
 *
 * Each device numbers its invoices from 1 and puts the hash of the invoice before
 * into every new one. All its documents share this chain, credit and debit notes
 * too, and a rejected document keeps its place.
 *
 * Nothing is stored here: save the counter and hash of each invoice you issue,
 * and lock them while you issue the next one.
 */
class ChainPosition internal constructor (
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
            lib.fatoora_ChainPosition_destroy(handle)
    }

    companion object {
        internal val libClass: Class<ChainPositionLib> = ChainPositionLib::class.java
        internal val lib: ChainPositionLib = Native.load("fatoora_ffi", libClass)
        @JvmStatic

        /**
         * The position of a device's first invoice: counter 1 and the fixed initial hash.
         */
        fun first(): ChainPosition {

            val returnVal = lib.fatoora_ChainPosition_first();
            val selfEdges: List<Any> = listOf()
            val handle = returnVal
            val returnOpaque = ChainPosition(handle, selfEdges, true)
            return returnOpaque
        }
        @JvmStatic

        /**
         * The position after the invoice with this counter and hash.
         *
         * Pass the last invoice the device issued, even if it was rejected. Fails if
         * the counter is zero or has no successor, or if the hash is not the Base64 of
         * a 32-byte SHA-256 digest.
         */
        fun after(previousCounter: ULong, previousHash: String): Result<ChainPosition> {
            val previousHashSliceMemory = PrimitiveArrayTools.borrowUtf8(previousHash)

            val returnVal = lib.fatoora_ChainPosition_after(FFIUint64(previousCounter), previousHashSliceMemory.slice);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal
                    val returnOpaque = ChainPosition(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    val selfEdges: List<Any> = listOf()
                    val handle = returnVal.getNativeErr()!!
                    val returnOpaque = BindingError(handle, selfEdges, true)
                    return returnOpaque.err()
                }
            } finally {
                previousHashSliceMemory.close()
            }
        }
        @JvmStatic

        /**
         * The position after a signed invoice.
         *
         * Fails if its counter is zero or has no successor.
         */
        fun afterInvoice(previous: SignedInvoice): Result<ChainPosition> {

            val returnVal = lib.fatoora_ChainPosition_after_invoice(previous.handle);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal
                val returnOpaque = ChainPosition(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                val selfEdges: List<Any> = listOf()
                val handle = returnVal.getNativeErr()!!
                val returnOpaque = BindingError(handle, selfEdges, true)
                return returnOpaque.err()
            }
        }
    }

    /**
     * The invoice counter value (ICV) of the invoice at this position.
     */
    fun invoiceCounter(): ULong {

        val returnVal = lib.fatoora_ChainPosition_invoice_counter(handle);
        return (returnVal.toULong())
    }

    /**
     * The previous invoice hash (PIH) of the invoice at this position.
     */
    fun previousInvoiceHash(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_ChainPosition_previous_invoice_hash(handle, write);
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
     * Check that an unsigned invoice has this counter and this previous hash.
     *
     * Fails with an issue for each value that differs. Nothing else is checked.
     */
    fun checkFinalized(invoice: FinalizedInvoice): Result<Unit> {

        val returnVal = lib.fatoora_ChainPosition_check_finalized(handle, invoice.handle);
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
     * Check that a signed invoice has this counter and this previous hash.
     *
     * Fails with an issue for each value that differs. Nothing else is checked.
     */
    fun checkSigned(invoice: SignedInvoice): Result<Unit> {

        val returnVal = lib.fatoora_ChainPosition_check_signed(handle, invoice.handle);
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

}
