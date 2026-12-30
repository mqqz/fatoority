package com.fatoora.raw;
import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface OriginalInvoiceRefLib: Library {
    fun fatoora_OriginalInvoiceRef_destroy(handle: Pointer)
    fun fatoora_OriginalInvoiceRef_to_json(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_OriginalInvoiceRef_from_json(json: Slice): ResultPointerPointer
    fun fatoora_OriginalInvoiceRef_new(id: Slice, uuid: OptionSlice, date: OptionSlice, time: OptionSlice, typeCode: OptionSlice): ResultPointerPointer
    fun fatoora_OriginalInvoiceRef_issue_time(handle: Pointer, write: Pointer): OptionUnit
    fun fatoora_OriginalInvoiceRef_document_type_code(handle: Pointer, write: Pointer): OptionUnit
    fun fatoora_OriginalInvoiceRef_id(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_OriginalInvoiceRef_uuid(handle: Pointer, write: Pointer): OptionUnit
    fun fatoora_OriginalInvoiceRef_issue_date(handle: Pointer, write: Pointer): OptionUnit
}

class OriginalInvoiceRef internal constructor (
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
            lib.fatoora_OriginalInvoiceRef_destroy(handle)
    }

    companion object {
        internal val libClass: Class<OriginalInvoiceRefLib> = OriginalInvoiceRefLib::class.java
        internal val lib: OriginalInvoiceRefLib = Native.load("fatoora_ffi", libClass)
        @JvmStatic

        /**
         * Restore a value from its own `to_json`. Not for other JSON: nothing is checked.
         */
        fun fromJson(json: String): Result<OriginalInvoiceRef> {
            val jsonSliceMemory = PrimitiveArrayTools.borrowUtf8(json)

            val returnVal = lib.fatoora_OriginalInvoiceRef_from_json(jsonSliceMemory.slice);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal
                    val returnOpaque = OriginalInvoiceRef(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    val selfEdges: List<Any> = listOf()
                    val handle = returnVal.getNativeErr()!!
                    val returnOpaque = BindingError(handle, selfEdges, true)
                    return returnOpaque.err()
                }
            } finally {
                jsonSliceMemory.close()
            }
        }
        @JvmStatic

        fun new_(id: String, uuid: String?, date: String?, time: String?, typeCode: String?): Result<OriginalInvoiceRef> {
            val idSliceMemory = PrimitiveArrayTools.borrowUtf8(id)
            val uuidSliceMemory = uuid?.let { PrimitiveArrayTools.borrowUtf8(it) }
            val dateSliceMemory = date?.let { PrimitiveArrayTools.borrowUtf8(it) }
            val timeSliceMemory = time?.let { PrimitiveArrayTools.borrowUtf8(it) }
            val typeCodeSliceMemory = typeCode?.let { PrimitiveArrayTools.borrowUtf8(it) }

            val returnVal = lib.fatoora_OriginalInvoiceRef_new(idSliceMemory.slice, uuidSliceMemory?.let { OptionSlice.some(it.slice) } ?: OptionSlice.none(), dateSliceMemory?.let { OptionSlice.some(it.slice) } ?: OptionSlice.none(), timeSliceMemory?.let { OptionSlice.some(it.slice) } ?: OptionSlice.none(), typeCodeSliceMemory?.let { OptionSlice.some(it.slice) } ?: OptionSlice.none());
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal
                    val returnOpaque = OriginalInvoiceRef(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    val selfEdges: List<Any> = listOf()
                    val handle = returnVal.getNativeErr()!!
                    val returnOpaque = BindingError(handle, selfEdges, true)
                    return returnOpaque.err()
                }
            } finally {
                idSliceMemory.close()
                uuidSliceMemory?.close()
                dateSliceMemory?.close()
                timeSliceMemory?.close()
                typeCodeSliceMemory?.close()
            }
        }
    }

    /**
     * The exact value as JSON, for a binding that keeps no native object.
     */
    fun toJson(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_OriginalInvoiceRef_to_json(handle, write);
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

    fun issueTime(): String? {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_OriginalInvoiceRef_issue_time(handle, write);

        if (returnVal.option() == null) {
            DW.lib.diplomat_buffer_write_destroy(write)
            return null
        }

        val returnString = DW.writeToString(write)
        return returnString

    }

    fun documentTypeCode(): String? {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_OriginalInvoiceRef_document_type_code(handle, write);

        if (returnVal.option() == null) {
            DW.lib.diplomat_buffer_write_destroy(write)
            return null
        }

        val returnString = DW.writeToString(write)
        return returnString

    }

    fun id(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_OriginalInvoiceRef_id(handle, write);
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

    fun uuid(): String? {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_OriginalInvoiceRef_uuid(handle, write);

        if (returnVal.option() == null) {
            DW.lib.diplomat_buffer_write_destroy(write)
            return null
        }

        val returnString = DW.writeToString(write)
        return returnString

    }

    fun issueDate(): String? {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_OriginalInvoiceRef_issue_date(handle, write);

        if (returnVal.option() == null) {
            DW.lib.diplomat_buffer_write_destroy(write)
            return null
        }

        val returnString = DW.writeToString(write)
        return returnString

    }

}
