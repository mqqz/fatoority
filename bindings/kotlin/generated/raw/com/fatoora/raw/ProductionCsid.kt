package com.fatoora.raw;
import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface ProductionCsidLib: Library {
    fun fatoora_ProductionCsid_destroy(handle: Pointer)
    fun fatoora_ProductionCsid_new(environment: Int, requestId: OptionSlice, token: Slice, secret: Slice): ResultPointerPointer
    fun fatoora_ProductionCsid_decode_response(environment: Int, status: FFIUint16, body: Slice): ResultPointerPointer
    fun fatoora_ProductionCsid_env(handle: Pointer): ResultIntPointer
    fun fatoora_ProductionCsid_request_id(handle: Pointer, write: Pointer): OptionUnit
    fun fatoora_ProductionCsid_binary_security_token(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_ProductionCsid_secret(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_ProductionCsid_certificate(handle: Pointer): ResultPointerPointer
}

class ProductionCsid internal constructor (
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
            lib.fatoora_ProductionCsid_destroy(handle)
    }

    companion object {
        internal val libClass: Class<ProductionCsidLib> = ProductionCsidLib::class.java
        internal val lib: ProductionCsidLib = Native.load("fatoora_ffi", libClass)
        @JvmStatic

        fun new_(environment: Environment, requestId: String?, token: String, secret: String): Result<ProductionCsid> {
            val requestIdSliceMemory = requestId?.let { PrimitiveArrayTools.borrowUtf8(it) }
            val tokenSliceMemory = PrimitiveArrayTools.borrowUtf8(token)
            val secretSliceMemory = PrimitiveArrayTools.borrowUtf8(secret)

            val returnVal = lib.fatoora_ProductionCsid_new(environment.toNative(), requestIdSliceMemory?.let { OptionSlice.some(it.slice) } ?: OptionSlice.none(), tokenSliceMemory.slice, secretSliceMemory.slice);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal
                    val returnOpaque = ProductionCsid(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    val selfEdges: List<Any> = listOf()
                    val handle = returnVal.getNativeErr()!!
                    val returnOpaque = BindingError(handle, selfEdges, true)
                    return returnOpaque.err()
                }
            } finally {
                requestIdSliceMemory?.close()
                tokenSliceMemory.close()
                secretSliceMemory.close()
            }
        }
        @JvmStatic

        /**
         * Decode the response to a first production credential request from its HTTP
         * status and body, for example one stored before a restart. Decode a renewal
         * with `RenewalOutcome` instead. `environment` is the one the request went to:
         * the response does not say it. The body has the token and secret, so protect
         * it like the credentials.
         */
        fun decodeResponse(environment: Environment, status: UShort, body: UByteArray): Result<ProductionCsid> {
            val bodySliceMemory = PrimitiveArrayTools.borrow(body)

            val returnVal = lib.fatoora_ProductionCsid_decode_response(environment.toNative(), FFIUint16(status), bodySliceMemory.slice);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal
                    val returnOpaque = ProductionCsid(handle, selfEdges, true)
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
    }

    fun env(): Result<Environment> {

        val returnVal = lib.fatoora_ProductionCsid_env(handle);
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {
            return (Environment.fromNative(nativeOkVal)).ok()
        } else {
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

    fun requestId(): String? {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_ProductionCsid_request_id(handle, write);

        if (returnVal.option() == null) {
            DW.lib.diplomat_buffer_write_destroy(write)
            return null
        }

        val returnString = DW.writeToString(write)
        return returnString

    }

    fun binarySecurityToken(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_ProductionCsid_binary_security_token(handle, write);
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

    fun secret(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_ProductionCsid_secret(handle, write);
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
     * The certificate in the binary security token, to sign invoices with or to check its expiry.
     */
    fun certificate(): Result<Certificate> {

        val returnVal = lib.fatoora_ProductionCsid_certificate(handle);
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
