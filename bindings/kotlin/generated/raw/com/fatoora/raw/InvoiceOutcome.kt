package com.fatoora.raw

import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface InvoiceOutcomeLib: Library {
}
/**
 * Classification of a submission response. `Duplicate` means ZATCA had
 * already accepted an invoice with the same hash (HTTP 208 from clearance,
 * HTTP 409 from reporting a simplified invoice); treat it as accepted and stop resending.
*/
enum class InvoiceOutcome {
    Unknown,
    Accepted,
    Rejected,
    Duplicate;

    fun toNative(): Int {
        return this.ordinal
    }


    companion object {
        internal val libClass: Class<InvoiceOutcomeLib> = InvoiceOutcomeLib::class.java
        internal val lib: InvoiceOutcomeLib = Native.load("fatoora_ffi", libClass)
        fun fromNative(native: Int): InvoiceOutcome {
            return InvoiceOutcome.entries[native]
        }

        fun default(): InvoiceOutcome {
            return Unknown
        }
    }
}
