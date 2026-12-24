package com.fatoora.raw;
import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface PendingInvoiceSignatureLib: Library {
    fun fatoora_PendingInvoiceSignature_destroy(handle: Pointer)
    fun fatoora_PendingInvoiceSignature_prehash(handle: Pointer): Slice
    fun fatoora_PendingInvoiceSignature_finish_der(handle: Pointer, signature: Slice): ResultPointerPointer
    fun fatoora_PendingInvoiceSignature_finish_raw(handle: Pointer, signature: Slice): ResultPointerPointer
}
/**
 * An invoice prepared for an external signer. Sign `prehash` as-is, then finish.
 */
class PendingInvoiceSignature internal constructor (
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
            lib.fatoora_PendingInvoiceSignature_destroy(handle)
    }

    companion object {
        internal val libClass: Class<PendingInvoiceSignatureLib> = PendingInvoiceSignatureLib::class.java
        internal val lib: PendingInvoiceSignatureLib = Native.load("fatoora_ffi", libClass)
    }

    /**
     * The exact 32 bytes to sign with ECDSA secp256k1. Do not hash them again.
     */
    fun prehash(): UByteArray {
        // This lifetime edge depends on lifetimes: 'a
        val aEdges: MutableList<Any> = mutableListOf(this);

        val returnVal = lib.fatoora_PendingInvoiceSignature_prehash(handle);
            return PrimitiveArrayTools.getUByteArray(returnVal)
    }

    /**
     * Finish with a DER ECDSA signature. Consumes the pending signature, even on failure.
     */
    fun finishDer(signature: UByteArray): Result<SignedInvoice> {
        val signatureSliceMemory = PrimitiveArrayTools.borrow(signature)

        val returnVal = lib.fatoora_PendingInvoiceSignature_finish_der(handle, signatureSliceMemory.slice);
        try {
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal
                val returnOpaque = SignedInvoice(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                val selfEdges: List<Any> = listOf()
                val handle = returnVal.getNativeErr()!!
                val returnOpaque = BindingError(handle, selfEdges, true)
                return returnOpaque.err()
            }
        } finally {
            signatureSliceMemory.close()
        }
    }

    /**
     * Finish with a raw 64-byte `r ‖ s` signature. Consumes the pending signature, even on failure.
     */
    fun finishRaw(signature: UByteArray): Result<SignedInvoice> {
        val signatureSliceMemory = PrimitiveArrayTools.borrow(signature)

        val returnVal = lib.fatoora_PendingInvoiceSignature_finish_raw(handle, signatureSliceMemory.slice);
        try {
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal
                val returnOpaque = SignedInvoice(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                val selfEdges: List<Any> = listOf()
                val handle = returnVal.getNativeErr()!!
                val returnOpaque = BindingError(handle, selfEdges, true)
                return returnOpaque.err()
            }
        } finally {
            signatureSliceMemory.close()
        }
    }

}
