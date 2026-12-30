package com.fatoora.raw;
import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface IssuanceReportLib: Library {
    fun fatoora_IssuanceReport_destroy(handle: Pointer)
    fun fatoora_IssuanceReport_outcome(handle: Pointer): Int
    fun fatoora_IssuanceReport_profile_report(handle: Pointer): Pointer
    fun fatoora_IssuanceReport_additional_findings_len(handle: Pointer): FFISizet
    fun fatoora_IssuanceReport_additional_finding(handle: Pointer, index: FFISizet): ResultPointerPointer
    fun fatoora_IssuanceReport_to_json(handle: Pointer, write: Pointer): ResultUnitPointer
}
/**
 * Everything one run of the checks before issuance established, whether it passed or not.
 *
 * This is the record to store. Its outcome is the verdict on the whole run, and its
 * findings include those about the counter and the certificate, which the profile report
 * alone does not have.
 */
class IssuanceReport internal constructor (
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
            lib.fatoora_IssuanceReport_destroy(handle)
    }

    companion object {
        internal val libClass: Class<IssuanceReportLib> = IssuanceReportLib::class.java
        internal val lib: IssuanceReportLib = Native.load("fatoora_ffi", libClass)
    }

    /**
     * The verdict on the whole run.
     */
    fun outcome(): IssuanceOutcome {

        val returnVal = lib.fatoora_IssuanceReport_outcome(handle);
        return (IssuanceOutcome.fromNative(returnVal))
    }

    /**
     * The report of the ZATCA profile alone, with the profile, the evaluation time and the
     * coverage of each stage. It is not the verdict: it can be valid in a rejected run,
     * when only the counter or the certificate is wrong.
     */
    fun profileReport(): ZatcaValidationReport {

        val returnVal = lib.fatoora_IssuanceReport_profile_report(handle);
        val selfEdges: List<Any> = listOf()
        val handle = returnVal
        val returnOpaque = ZatcaValidationReport(handle, selfEdges, true)
        return returnOpaque
    }

    fun additionalFindingsLen(): ULong {

        val returnVal = lib.fatoora_IssuanceReport_additional_findings_len(handle);
        return (returnVal.toULong())
    }

    /**
     * The finding at `index` of the checks that the profile does not have, about the
     * counter and the certificate; errors and warnings.
     */
    fun additionalFinding(index: ULong): Result<ZatcaFinding> {

        val returnVal = lib.fatoora_IssuanceReport_additional_finding(handle, FFISizet(index));
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {
            val selfEdges: List<Any> = listOf()
            val handle = nativeOkVal
            val returnOpaque = ZatcaFinding(handle, selfEdges, true)
            return returnOpaque.ok()
        } else {
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

    /**
     * The report serialized as JSON: `schema_version`, `outcome`, `profile_report` and
     * `additional_findings`.
     */
    fun toJson(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_IssuanceReport_to_json(handle, write);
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

}
