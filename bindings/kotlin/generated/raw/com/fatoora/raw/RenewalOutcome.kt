package com.fatoora.raw;
import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface RenewalOutcomeLib: Library {
    fun fatoora_RenewalOutcome_destroy(handle: Pointer)
    fun fatoora_RenewalOutcome_decode_response(environment: Int, status: FFIUint16, body: Slice): ResultPointerPointer
    fun fatoora_RenewalOutcome_compliance_csid(handle: Pointer): ResultPointerPointer
    fun fatoora_RenewalOutcome_production_csid(handle: Pointer): ResultPointerPointer
}
/**
 * What ZATCA returned for a renewal. Exactly one of the two credentials is
 * present: compliance credentials that must pass the compliance checks first, or
 * the new production credentials. Keep the current production credentials until
 * you have the new ones.
 */
class RenewalOutcome internal constructor (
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
            lib.fatoora_RenewalOutcome_destroy(handle)
    }

    companion object {
        internal val libClass: Class<RenewalOutcomeLib> = RenewalOutcomeLib::class.java
        internal val lib: RenewalOutcomeLib = Native.load("fatoora_ffi", libClass)
        @JvmStatic

        /**
         * Decode the response to a renewal from its HTTP status and body, for example
         * one stored before a restart. `environment` is the one the request went to:
         * the response does not say it. The body has the token and secret, so protect
         * it like the credentials.
         */
        fun decodeResponse(environment: Environment, status: UShort, body: UByteArray): Result<RenewalOutcome> {
            val bodySliceMemory = PrimitiveArrayTools.borrow(body)

            val returnVal = lib.fatoora_RenewalOutcome_decode_response(environment.toNative(), FFIUint16(status), bodySliceMemory.slice);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal
                    val returnOpaque = RenewalOutcome(handle, selfEdges, true)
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
     * The credentials for the compliance checks, to exchange for production
     * credentials afterwards. Absent when the renewal is complete.
     */
    fun complianceCsid(): Result<ComplianceCsid?> {

        val returnVal = lib.fatoora_RenewalOutcome_compliance_csid(handle);
        val nativeOkVal = returnVal.getNativeOk();
        if (returnVal.isOk == 1.toByte()) {
            val selfEdges: List<Any> = listOf()
            val handle = nativeOkVal ?: return Result.success(null)
            val returnOpaque = ComplianceCsid(handle, selfEdges, true)
            return returnOpaque.ok()
        } else {
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

    /**
     * The new production credentials. Absent while compliance checks are required.
     */
    fun productionCsid(): Result<ProductionCsid?> {

        val returnVal = lib.fatoora_RenewalOutcome_production_csid(handle);
        val nativeOkVal = returnVal.getNativeOk();
        if (returnVal.isOk == 1.toByte()) {
            val selfEdges: List<Any> = listOf()
            val handle = nativeOkVal ?: return Result.success(null)
            val returnOpaque = ProductionCsid(handle, selfEdges, true)
            return returnOpaque.ok()
        } else {
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

}
