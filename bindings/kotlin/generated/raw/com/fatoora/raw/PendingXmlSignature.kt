package com.fatoora.raw;
import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface PendingXmlSignatureLib: Library {
    fun fatoora_PendingXmlSignature_destroy(handle: Pointer)
    fun fatoora_PendingXmlSignature_prehash(handle: Pointer): Slice
    fun fatoora_PendingXmlSignature_finish_der(handle: Pointer, signature: Slice, write: Pointer): ResultUnitPointer
    fun fatoora_PendingXmlSignature_finish_raw(handle: Pointer, signature: Slice, write: Pointer): ResultUnitPointer
}
/**
 * Invoice XML prepared for an external signer. Sign `prehash` as-is, then finish.
 */
class PendingXmlSignature internal constructor (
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
            lib.fatoora_PendingXmlSignature_destroy(handle)
    }

    companion object {
        internal val libClass: Class<PendingXmlSignatureLib> = PendingXmlSignatureLib::class.java
        internal val lib: PendingXmlSignatureLib = Native.load("fatoora_ffi", libClass)
    }

    /**
     * The exact 32 bytes to sign with ECDSA secp256k1. Do not hash them again.
     */
    fun prehash(): UByteArray {
        // This lifetime edge depends on lifetimes: 'a
        val aEdges: MutableList<Any> = mutableListOf(this);

        val returnVal = lib.fatoora_PendingXmlSignature_prehash(handle);
            return PrimitiveArrayTools.getUByteArray(returnVal)
    }

    /**
     * Finish with a DER ECDSA signature and return the signed XML. Consumes the pending signature.
     */
    fun finishDer(signature: UByteArray): Result<String> {
        val signatureSliceMemory = PrimitiveArrayTools.borrow(signature)
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_PendingXmlSignature_finish_der(handle, signatureSliceMemory.slice, write);
        try {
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
        } finally {
            signatureSliceMemory.close()
        }
    }

    /**
     * Finish with a raw 64-byte `r ‖ s` signature and return the signed XML. Consumes the pending signature.
     */
    fun finishRaw(signature: UByteArray): Result<String> {
        val signatureSliceMemory = PrimitiveArrayTools.borrow(signature)
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_PendingXmlSignature_finish_raw(handle, signatureSliceMemory.slice, write);
        try {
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
        } finally {
            signatureSliceMemory.close()
        }
    }

}
