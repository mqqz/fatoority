package com.fatoora.raw

import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface InvoiceOperationLib: Library {
}
/**
 * The kind of invoice request a response answers, which decides how to read it.
*/
enum class InvoiceOperation {
    Reporting,
    Clearance,
    Compliance,
    StandardReporting;

    fun toNative(): Int {
        return this.ordinal
    }


    companion object {
        internal val libClass: Class<InvoiceOperationLib> = InvoiceOperationLib::class.java
        internal val lib: InvoiceOperationLib = Native.load("fatoora_ffi", libClass)
        fun fromNative(native: Int): InvoiceOperation {
            return InvoiceOperation.entries[native]
        }

        fun default(): InvoiceOperation {
            return Reporting
        }
    }
}
