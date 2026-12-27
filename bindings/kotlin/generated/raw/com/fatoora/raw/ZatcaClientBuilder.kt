package com.fatoora.raw;
import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface ZatcaClientBuilderLib: Library {
    fun fatoora_ZatcaClientBuilder_destroy(handle: Pointer)
    fun fatoora_ZatcaClientBuilder_new(config: Pointer): Pointer
    fun fatoora_ZatcaClientBuilder_set_timeout(handle: Pointer, timeoutMs: FFIUint32): ResultUnitPointer
    fun fatoora_ZatcaClientBuilder_set_connect_timeout(handle: Pointer, timeoutMs: FFIUint32): ResultUnitPointer
    fun fatoora_ZatcaClientBuilder_set_max_response_bytes(handle: Pointer, bytes: FFIUint32): ResultUnitPointer
    fun fatoora_ZatcaClientBuilder_set_endpoint(handle: Pointer, url: Slice): ResultUnitPointer
    fun fatoora_ZatcaClientBuilder_set_proxy(handle: Pointer, url: Slice): ResultUnitPointer
    fun fatoora_ZatcaClientBuilder_disable_proxy(handle: Pointer): ResultUnitPointer
    fun fatoora_ZatcaClientBuilder_disable_sandbox_clearance(handle: Pointer): ResultUnitPointer
    fun fatoora_ZatcaClientBuilder_build(handle: Pointer): ResultPointerPointer
}
/**
 * Settings for a client. Everything you do not set keeps its default: 60
 * seconds for a request, 10 seconds to connect, 16 MiB for a response, the
 * address of the environment, and the proxy settings of the system.
 */
class ZatcaClientBuilder internal constructor (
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
            lib.fatoora_ZatcaClientBuilder_destroy(handle)
    }

    companion object {
        internal val libClass: Class<ZatcaClientBuilderLib> = ZatcaClientBuilderLib::class.java
        internal val lib: ZatcaClientBuilderLib = Native.load("fatoora_ffi", libClass)
        @JvmStatic

        fun new_(config: Config): ZatcaClientBuilder {

            val returnVal = lib.fatoora_ZatcaClientBuilder_new(config.handle);
            val selfEdges: List<Any> = listOf()
            val handle = returnVal
            val returnOpaque = ZatcaClientBuilder(handle, selfEdges, true)
            return returnOpaque
        }
    }

    /**
     * Limit each whole request, from connecting until the response is read, in
     * milliseconds. After a timeout ZATCA may still have processed the request.
     */
    fun setTimeout(timeoutMs: UInt): Result<Unit> {

        val returnVal = lib.fatoora_ZatcaClientBuilder_set_timeout(handle, FFIUint32(timeoutMs));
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
     * Limit making a connection, with the DNS lookup and the TLS handshake, in
     * milliseconds. It counts towards the timeout of the request.
     */
    fun setConnectTimeout(timeoutMs: UInt): Result<Unit> {

        val returnVal = lib.fatoora_ZatcaClientBuilder_set_connect_timeout(handle, FFIUint32(timeoutMs));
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
     * Limit the size of a response, in bytes. Reading stops at the limit, and the
     * request fails with a network error.
     */
    fun setMaxResponseBytes(bytes: UInt): Result<Unit> {

        val returnVal = lib.fatoora_ZatcaClientBuilder_set_max_response_bytes(handle, FFIUint32(bytes));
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
     * Send the requests, with the credentials and invoices in them, to another
     * address: a test server, or a gateway that you are allowed to use. A
     * production client only takes an https address, or http to this machine.
     */
    fun setEndpoint(url: String): Result<Unit> {
        val urlSliceMemory = PrimitiveArrayTools.borrowUtf8(url)

        val returnVal = lib.fatoora_ZatcaClientBuilder_set_endpoint(handle, urlSliceMemory.slice);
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
            urlSliceMemory.close()
        }
    }

    /**
     * Send every request through this HTTP proxy, whatever the proxy settings of
     * the system are. The URL can have a user name and password. A production
     * client does not take a proxy together with an http endpoint.
     */
    fun setProxy(url: String): Result<Unit> {
        val urlSliceMemory = PrimitiveArrayTools.borrowUtf8(url)

        val returnVal = lib.fatoora_ZatcaClientBuilder_set_proxy(handle, urlSliceMemory.slice);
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
            urlSliceMemory.close()
        }
    }

    /**
     * Connect directly, and ignore the proxy settings of the system.
     */
    fun disableProxy(): Result<Unit> {

        val returnVal = lib.fatoora_ZatcaClientBuilder_disable_proxy(handle);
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
     * Make the sandbox answer every clearance as if ZATCA had disabled clearance, to try
     * what your application does then. It changes nothing at ZATCA. For simulation and
     * production it is an invalid setting.
     */
    fun disableSandboxClearance(): Result<Unit> {

        val returnVal = lib.fatoora_ZatcaClientBuilder_disable_sandbox_clearance(handle);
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
     * Create the client. Invalid settings are reported here. The builder can be
     * used again.
     */
    fun build(): Result<ZatcaClient> {

        val returnVal = lib.fatoora_ZatcaClientBuilder_build(handle);
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {
            val selfEdges: List<Any> = listOf()
            val handle = nativeOkVal
            val returnOpaque = ZatcaClient(handle, selfEdges, true)
            return returnOpaque.ok()
        } else {
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

}
