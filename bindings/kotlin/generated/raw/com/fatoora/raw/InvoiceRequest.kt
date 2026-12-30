package com.fatoora.raw;
import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface InvoiceRequestLib: Library {
    fun fatoora_InvoiceRequest_destroy(handle: Pointer)
    fun fatoora_InvoiceRequest_method(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_InvoiceRequest_url(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_InvoiceRequest_headers_json(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_InvoiceRequest_body(handle: Pointer): ResultPointerPointer
    fun fatoora_InvoiceRequest_operation(handle: Pointer): ResultIntPointer
    fun fatoora_InvoiceRequest_decode(handle: Pointer, status: FFIUint16, body: Slice): ResultPointerPointer
    fun fatoora_InvoiceRequest_decode_response(handle: Pointer, response: Pointer): ResultPointerPointer
}
/**
 * Owned request and decoding context; contains credentials.
 */
class InvoiceRequest internal constructor (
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
            lib.fatoora_InvoiceRequest_destroy(handle)
    }

    companion object {
        internal val libClass: Class<InvoiceRequestLib> = InvoiceRequestLib::class.java
        internal val lib: InvoiceRequestLib = Native.load("fatoora_ffi", libClass)
    }

    fun method(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_InvoiceRequest_method(handle, write);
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

    fun url(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_InvoiceRequest_url(handle, write);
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

    fun headersJson(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_InvoiceRequest_headers_json(handle, write);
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

    fun body(): Result<Bytes> {

        val returnVal = lib.fatoora_InvoiceRequest_body(handle);
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {
            val selfEdges: List<Any> = listOf()
            val handle = nativeOkVal
            val returnOpaque = Bytes(handle, selfEdges, true)
            return returnOpaque.ok()
        } else {
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

    /**
     * The operation of this request. Store it with the response to decode that later
     * with `ValidationResponse`.
     */
    fun operation(): Result<InvoiceOperation> {

        val returnVal = lib.fatoora_InvoiceRequest_operation(handle);
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {
            return (InvoiceOperation.fromNative(nativeOkVal)).ok()
        } else {
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

    fun decode(status: UShort, body: UByteArray): Result<ValidationResponse> {
        val bodySliceMemory = PrimitiveArrayTools.borrow(body)

        val returnVal = lib.fatoora_InvoiceRequest_decode(handle, FFIUint16(status), bodySliceMemory.slice);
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

    /**
     * Decode a response from `ZatcaClient.send`. A body that is not complete is a network
     * error, unless the status says enough.
     */
    fun decodeResponse(response: ZatcaHttpResponse): Result<ValidationResponse> {

        val returnVal = lib.fatoora_InvoiceRequest_decode_response(handle, response.handle);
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
