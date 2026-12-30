package com.fatoora.raw;
import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface BindingErrorLib: Library {
    fun fatoora_BindingError_destroy(handle: Pointer)
    fun fatoora_BindingError_code(handle: Pointer): Int
    fun fatoora_BindingError_message(handle: Pointer, write: Pointer): Unit
    fun fatoora_BindingError_details_json(handle: Pointer, write: Pointer): Unit
    fun fatoora_BindingError_issuance_report(handle: Pointer): Pointer?
    fun fatoora_BindingError_issuance_findings_len(handle: Pointer): FFISizet
    fun fatoora_BindingError_issuance_finding(handle: Pointer, index: FFISizet): Pointer?
}

class BindingError internal constructor (
    internal val handle: Pointer,
    // These ensure that anything that is borrowed is kept alive and not cleaned
    // up by the garbage collector.
    internal val selfEdges: List<Any>,
    @Volatile
    internal var owned: Boolean,
): Exception("Rust error result for BindingError")  {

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
            lib.fatoora_BindingError_destroy(handle)
    }

    companion object {
        internal val libClass: Class<BindingErrorLib> = BindingErrorLib::class.java
        internal val lib: BindingErrorLib = Native.load("fatoora_ffi", libClass)
    }

    fun code(): Int {

        val returnVal = lib.fatoora_BindingError_code(handle);
        return (returnVal)
    }

    fun message(): String {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_BindingError_message(handle, write);

        val returnString = DW.writeToString(write)
        return returnString
    }

    fun detailsJson(): String {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_BindingError_details_json(handle, write);

        val returnString = DW.writeToString(write)
        return returnString
    }

    /**
     * The report of a failed check before issuance, with its outcome and every finding, or
     * null for every other error.
     */
    fun issuanceReport(): IssuanceReport? {

        val returnVal = lib.fatoora_BindingError_issuance_report(handle);
        val selfEdges: List<Any> = listOf()
        val handle = returnVal ?: return null
        val returnOpaque = IssuanceReport(handle, selfEdges, true)
        return returnOpaque
    }

    /**
     * How many findings a failed check before issuance has, warnings too; 0 for every
     * other error.
     */
    fun issuanceFindingsLen(): ULong {

        val returnVal = lib.fatoora_BindingError_issuance_findings_len(handle);
        return (returnVal.toULong())
    }

    /**
     * The finding at `index`: those of the profile report, then those of the checks that
     * it does not cover. Null if there is none.
     */
    fun issuanceFinding(index: ULong): ZatcaFinding? {

        val returnVal = lib.fatoora_BindingError_issuance_finding(handle, FFISizet(index));
        val selfEdges: List<Any> = listOf()
        val handle = returnVal ?: return null
        val returnOpaque = ZatcaFinding(handle, selfEdges, true)
        return returnOpaque
    }

}
