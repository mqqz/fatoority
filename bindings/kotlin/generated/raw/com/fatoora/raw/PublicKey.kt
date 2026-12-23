package com.fatoora.raw;
import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface PublicKeyLib: Library {
    fun fatoora_PublicKey_destroy(handle: Pointer)
    fun fatoora_PublicKey_from_spki_der(der: Slice): ResultPointerPointer
    fun fatoora_PublicKey_from_spki_pem(pem: Slice): ResultPointerPointer
    fun fatoora_PublicKey_from_sec1(point: Slice): ResultPointerPointer
}
/**
 * A secp256k1 public key, for building a CSR for an external key.
 */
class PublicKey internal constructor (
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
            lib.fatoora_PublicKey_destroy(handle)
    }

    companion object {
        internal val libClass: Class<PublicKeyLib> = PublicKeyLib::class.java
        internal val lib: PublicKeyLib = Native.load("fatoora_ffi", libClass)
        @JvmStatic

        /**
         * DER `SubjectPublicKeyInfo`, as returned by AWS KMS.
         */
        fun fromSpkiDer(der: UByteArray): Result<PublicKey> {
            val derSliceMemory = PrimitiveArrayTools.borrow(der)

            val returnVal = lib.fatoora_PublicKey_from_spki_der(derSliceMemory.slice);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal
                    val returnOpaque = PublicKey(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    val selfEdges: List<Any> = listOf()
                    val handle = returnVal.getNativeErr()!!
                    val returnOpaque = BindingError(handle, selfEdges, true)
                    return returnOpaque.err()
                }
            } finally {
                derSliceMemory.close()
            }
        }
        @JvmStatic

        /**
         * PEM `SubjectPublicKeyInfo` (`BEGIN PUBLIC KEY`).
         */
        fun fromSpkiPem(pem: String): Result<PublicKey> {
            val pemSliceMemory = PrimitiveArrayTools.borrowUtf8(pem)

            val returnVal = lib.fatoora_PublicKey_from_spki_pem(pemSliceMemory.slice);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal
                    val returnOpaque = PublicKey(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    val selfEdges: List<Any> = listOf()
                    val handle = returnVal.getNativeErr()!!
                    val returnOpaque = BindingError(handle, selfEdges, true)
                    return returnOpaque.err()
                }
            } finally {
                pemSliceMemory.close()
            }
        }
        @JvmStatic

        /**
         * SEC1 point, uncompressed (65 bytes) or compressed (33 bytes).
         */
        fun fromSec1(point: UByteArray): Result<PublicKey> {
            val pointSliceMemory = PrimitiveArrayTools.borrow(point)

            val returnVal = lib.fatoora_PublicKey_from_sec1(pointSliceMemory.slice);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal
                    val returnOpaque = PublicKey(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    val selfEdges: List<Any> = listOf()
                    val handle = returnVal.getNativeErr()!!
                    val returnOpaque = BindingError(handle, selfEdges, true)
                    return returnOpaque.err()
                }
            } finally {
                pointSliceMemory.close()
            }
        }
    }

}
