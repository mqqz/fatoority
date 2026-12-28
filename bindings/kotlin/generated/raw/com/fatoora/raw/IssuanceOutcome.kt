package com.fatoora.raw

import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface IssuanceOutcomeLib: Library {
}
/**
 * How the checks before issuance ended.
*/
enum class IssuanceOutcome {
    Incomplete,
    Passed,
    Rejected;

    fun toNative(): Int {
        return this.ordinal
    }


    companion object {
        internal val libClass: Class<IssuanceOutcomeLib> = IssuanceOutcomeLib::class.java
        internal val lib: IssuanceOutcomeLib = Native.load("fatoora_ffi", libClass)
        fun fromNative(native: Int): IssuanceOutcome {
            return IssuanceOutcome.entries[native]
        }

        fun default(): IssuanceOutcome {
            return Incomplete
        }
    }
}
