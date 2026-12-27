package com.fatoora.raw;
import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface XmlLib: Library {
    fun fatoora_Xml_destroy(handle: Pointer)
    fun fatoora_Xml_begin_signing(xml: Slice, certificate: Pointer): ResultPointerPointer
    fun fatoora_Xml_begin_signing_at(xml: Slice, certificate: Pointer, signingTime: Slice): ResultPointerPointer
    fun fatoora_Xml_validate_zatca_with_previous_invoice_hash(xml: Slice, previousInvoiceHash: OptionSlice, evaluatedAt: OptionSlice): ResultPointerPointer
    fun fatoora_Xml_validate(xml: Slice): ResultBytePointer
    fun fatoora_Xml_compute_invoice_hash(xml: Slice, write: Pointer): ResultUnitPointer
    fun fatoora_Xml_hash(xml: Slice, write: Pointer): ResultUnitPointer
}

class Xml internal constructor (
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
            lib.fatoora_Xml_destroy(handle)
    }

    companion object {
        internal val libClass: Class<XmlLib> = XmlLib::class.java
        internal val lib: XmlLib = Native.load("fatoora_ffi", libClass)
        @JvmStatic

        /**
         * Prepare invoice XML for an external signer (HSM, KMS, ...).
         */
        fun beginSigning(xml: String, certificate: Certificate): Result<PendingXmlSignature> {
            val xmlSliceMemory = PrimitiveArrayTools.borrowUtf8(xml)

            val returnVal = lib.fatoora_Xml_begin_signing(xmlSliceMemory.slice, certificate.handle);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal
                    val returnOpaque = PendingXmlSignature(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    val selfEdges: List<Any> = listOf()
                    val handle = returnVal.getNativeErr()!!
                    val returnOpaque = BindingError(handle, selfEdges, true)
                    return returnOpaque.err()
                }
            } finally {
                xmlSliceMemory.close()
            }
        }
        @JvmStatic

        /**
         * `begin_signing` at a time that you give (RFC 3339) instead of the time of the system
         * clock. The certificate must be valid at that time, and it is the signing time in
         * the invoice. For an application that decides with another clock, such as its
         * database, and for tests. JavaScript's `begin_signing` passes the time of the host,
         * because WASM has no clock.
         */
        fun beginSigningAt(xml: String, certificate: Certificate, signingTime: String): Result<PendingXmlSignature> {
            val xmlSliceMemory = PrimitiveArrayTools.borrowUtf8(xml)
            val signingTimeSliceMemory = PrimitiveArrayTools.borrowUtf8(signingTime)

            val returnVal = lib.fatoora_Xml_begin_signing_at(xmlSliceMemory.slice, certificate.handle, signingTimeSliceMemory.slice);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal
                    val returnOpaque = PendingXmlSignature(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    val selfEdges: List<Any> = listOf()
                    val handle = returnVal.getNativeErr()!!
                    val returnOpaque = BindingError(handle, selfEdges, true)
                    return returnOpaque.err()
                }
            } finally {
                xmlSliceMemory.close()
                signingTimeSliceMemory.close()
            }
        }
        @JvmStatic

        /**
         * `validate_zatca` with the options as arguments instead of JSON.
         *
         * `previous_invoice_hash` is the hash of the invoice before this one: without it the
         * stage that needs it reports `ContextRequired`, and the report is incomplete.
         * `evaluated_at` is the RFC 3339 time for the time-dependent rules, now if absent.
         */
        fun validateZatcaWithPreviousInvoiceHash(xml: String, previousInvoiceHash: String?, evaluatedAt: String?): Result<ZatcaValidationReport> {
            val xmlSliceMemory = PrimitiveArrayTools.borrowUtf8(xml)
            val previousInvoiceHashSliceMemory = previousInvoiceHash?.let { PrimitiveArrayTools.borrowUtf8(it) }
            val evaluatedAtSliceMemory = evaluatedAt?.let { PrimitiveArrayTools.borrowUtf8(it) }

            val returnVal = lib.fatoora_Xml_validate_zatca_with_previous_invoice_hash(xmlSliceMemory.slice, previousInvoiceHashSliceMemory?.let { OptionSlice.some(it.slice) } ?: OptionSlice.none(), evaluatedAtSliceMemory?.let { OptionSlice.some(it.slice) } ?: OptionSlice.none());
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal
                    val returnOpaque = ZatcaValidationReport(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    val selfEdges: List<Any> = listOf()
                    val handle = returnVal.getNativeErr()!!
                    val returnOpaque = BindingError(handle, selfEdges, true)
                    return returnOpaque.err()
                }
            } finally {
                xmlSliceMemory.close()
                previousInvoiceHashSliceMemory?.close()
                evaluatedAtSliceMemory?.close()
            }
        }
        @JvmStatic

        /**
         * Check the XML against the UBL schema and business rules, mirroring core
         * `Validator::validate_xml`. Returns true or a validation error.
         */
        fun validate(xml: String): Result<Boolean> {
            val xmlSliceMemory = PrimitiveArrayTools.borrowUtf8(xml)

            val returnVal = lib.fatoora_Xml_validate(xmlSliceMemory.slice);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    return (nativeOkVal > 0).ok()
                } else {
                    val selfEdges: List<Any> = listOf()
                    val handle = returnVal.getNativeErr()!!
                    val returnOpaque = BindingError(handle, selfEdges, true)
                    return returnOpaque.err()
                }
            } finally {
                xmlSliceMemory.close()
            }
        }
        @JvmStatic

        /**
         * The Base64 invoice hash of invoice XML, signed or not. This is not a
         * checksum of the text: the signature and the QR code are left out. It does not
         * check the signature or the hash inside the invoice.
         */
        fun computeInvoiceHash(xml: String): Result<String> {
            val xmlSliceMemory = PrimitiveArrayTools.borrowUtf8(xml)
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.fatoora_Xml_compute_invoice_hash(xmlSliceMemory.slice, write);
            try {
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
            } finally {
                xmlSliceMemory.close()
            }
        }
        @JvmStatic

        /**
         * Deprecated: the former name of `compute_invoice_hash`.
         */
        fun hash(xml: String): Result<String> {
            val xmlSliceMemory = PrimitiveArrayTools.borrowUtf8(xml)
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.fatoora_Xml_hash(xmlSliceMemory.slice, write);
            try {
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
            } finally {
                xmlSliceMemory.close()
            }
        }
    }

}
