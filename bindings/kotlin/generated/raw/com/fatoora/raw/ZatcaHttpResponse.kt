package com.fatoora.raw;
import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface ZatcaHttpResponseLib: Library {
    fun fatoora_HttpResponse_destroy(handle: Pointer)
    fun fatoora_HttpResponse_new(status: FFIUint16, body: Slice): ResultPointerPointer
    fun fatoora_HttpResponse_add_header(handle: Pointer, name: Slice, value: Slice): ResultUnitPointer
    fun fatoora_HttpResponse_mark_incomplete(handle: Pointer): ResultUnitPointer
    fun fatoora_HttpResponse_mark_too_large(handle: Pointer, limit: FFIUint32): ResultUnitPointer
    fun fatoora_HttpResponse_status(handle: Pointer): FFIUint16
    fun fatoora_HttpResponse_headers_json(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_HttpResponse_header(handle: Pointer, name: Slice, write: Pointer): OptionUnit
    fun fatoora_HttpResponse_body(handle: Pointer): ResultPointerPointer
    fun fatoora_HttpResponse_is_complete(handle: Pointer): Byte
    fun fatoora_HttpResponse_exceeded_limit(handle: Pointer): OptionFFIUint32
    fun fatoora_HttpResponse_retry_after_seconds(handle: Pointer): OptionFFIUint32
}
/**
 * An HTTP response as it arrived, before it is decoded. Store its status and body, with
 * the operation or environment of the request, to decode it again later.
 *
 * The body can have an invoice, or the token and secret of new credentials, so protect
 * it and keep it out of your logs.
 */
class ZatcaHttpResponse internal constructor (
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
            lib.fatoora_HttpResponse_destroy(handle)
    }

    companion object {
        internal val libClass: Class<ZatcaHttpResponseLib> = ZatcaHttpResponseLib::class.java
        internal val lib: ZatcaHttpResponseLib = Native.load("fatoora_ffi", libClass)
        @JvmStatic

        /**
         * A response that you received with your own HTTP client or stored, for
         * `decode_response` of the request or `ValidationResponse::decode_http_response`. Then
         * add its headers: they say how long to wait. If part of the body is missing, call
         * `mark_incomplete`.
         */
        fun new_(status: UShort, body: UByteArray): Result<ZatcaHttpResponse> {
            val bodySliceMemory = PrimitiveArrayTools.borrow(body)

            val returnVal = lib.fatoora_HttpResponse_new(FFIUint16(status), bodySliceMemory.slice);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal
                    val returnOpaque = ZatcaHttpResponse(handle, selfEdges, true)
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

    /**
     * Add a header to a response that you made yourself. Repeat it for each value.
     */
    fun addHeader(name: String, value: String): Result<Unit> {
        val nameSliceMemory = PrimitiveArrayTools.borrowUtf8(name)
        val valueSliceMemory = PrimitiveArrayTools.borrowUtf8(value)

        val returnVal = lib.fatoora_HttpResponse_add_header(handle, nameSliceMemory.slice, valueSliceMemory.slice);
        try {
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                return Unit.ok()
            } else {
                val selfEdges: List<Any> = listOf()
                val handle = returnVal.getNativeErr()!!
                val returnOpaque = BindingError(handle, selfEdges, true)
                return returnOpaque.err()
            }
        } finally {
            nameSliceMemory.close()
            valueSliceMemory.close()
        }
    }

    /**
     * Say that part of the body is missing in a response that you made yourself, because
     * the connection broke, for example. It is then never decoded as ZATCA's whole answer.
     */
    fun markIncomplete(): Result<Unit> {

        val returnVal = lib.fatoora_HttpResponse_mark_incomplete(handle);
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
     * Say that the body of a response that you made yourself was not read to the end,
     * because it is larger than `limit` bytes. The response is then not complete, and
     * decoding it gives the error for a response that is too large, which the same
     * request gets again until the limit is raised.
     */
    fun markTooLarge(limit: UInt): Result<Unit> {

        val returnVal = lib.fatoora_HttpResponse_mark_too_large(handle, FFIUint32(limit));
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
     * The HTTP status.
     */
    fun status(): UShort {

        val returnVal = lib.fatoora_HttpResponse_status(handle);
        return (returnVal.toUShort())
    }

    /**
     * Every header, as a JSON list of name and value pairs.
     */
    fun headersJson(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_HttpResponse_headers_json(handle, write);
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
     * The first header with this name, in any case, or null when there is none.
     */
    fun header(name: String): String? {
        val nameSliceMemory = PrimitiveArrayTools.borrowUtf8(name)
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_HttpResponse_header(handle, nameSliceMemory.slice, write);
        try {

            if (returnVal.option() == null) {
                DW.lib.diplomat_buffer_write_destroy(write)
                return null
            }

            val returnString = DW.writeToString(write)
            return returnString

        } finally {
            nameSliceMemory.close()
        }
    }

    /**
     * The exact bytes of the body, or those that arrived if it is not complete.
     */
    fun body(): Result<Bytes> {

        val returnVal = lib.fatoora_HttpResponse_body(handle);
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
     * Whether the whole body was read. It is not if the connection broke, the request
     * timed out or the body is larger than the limit. If you store an incomplete response,
     * store that it is incomplete too.
     */
    fun isComplete(): Boolean {

        val returnVal = lib.fatoora_HttpResponse_is_complete(handle);
        return (returnVal > 0)
    }

    /**
     * The limit in bytes, if the body was not read to the end because it is larger than
     * that, or null: for a complete body and for one that broke off. Store it with an
     * incomplete response, because the two give different errors.
     */
    fun exceededLimit(): UInt? {

        val returnVal = lib.fatoora_HttpResponse_exceeded_limit(handle);
        return returnVal.option()?.toUInt()
    }

    /**
     * How many seconds the server asks you to wait, from the `Retry-After` header, or
     * null when it does not say.
     */
    fun retryAfterSeconds(): UInt? {

        val returnVal = lib.fatoora_HttpResponse_retry_after_seconds(handle);
        return returnVal.option()?.toUInt()
    }

}
