package com.fatoora.raw;
import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface InvoiceSignerLib: Library {
    fun fatoora_InvoiceSigner_destroy(handle: Pointer)
    fun fatoora_InvoiceSigner_from_pem(certPem: Slice, keyPem: Slice): ResultPointerPointer
    fun fatoora_InvoiceSigner_from_der(certDer: Slice, keyDer: Slice): ResultPointerPointer
    fun fatoora_InvoiceSigner_new(certificate: Pointer, key: Pointer): ResultPointerPointer
    fun fatoora_InvoiceSigner_certificate(handle: Pointer): Pointer
    fun fatoora_InvoiceSigner_sign(handle: Pointer, invoice: Pointer): ResultPointerPointer
    fun fatoora_InvoiceSigner_sign_at(handle: Pointer, invoice: Pointer, signingTime: Slice): ResultPointerPointer
    fun fatoora_InvoiceSigner_sign_xml(handle: Pointer, xml: Slice, write: Pointer): ResultUnitPointer
    fun fatoora_InvoiceSigner_sign_xml_at(handle: Pointer, xml: Slice, signingTime: Slice, write: Pointer): ResultUnitPointer
}

class InvoiceSigner internal constructor (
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
            lib.fatoora_InvoiceSigner_destroy(handle)
    }

    companion object {
        internal val libClass: Class<InvoiceSignerLib> = InvoiceSignerLib::class.java
        internal val lib: InvoiceSignerLib = Native.load("fatoora_ffi", libClass)
        @JvmStatic

        fun fromPem(certPem: String, keyPem: String): Result<InvoiceSigner> {
            val certPemSliceMemory = PrimitiveArrayTools.borrowUtf8(certPem)
            val keyPemSliceMemory = PrimitiveArrayTools.borrowUtf8(keyPem)

            val returnVal = lib.fatoora_InvoiceSigner_from_pem(certPemSliceMemory.slice, keyPemSliceMemory.slice);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal
                    val returnOpaque = InvoiceSigner(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    val selfEdges: List<Any> = listOf()
                    val handle = returnVal.getNativeErr()!!
                    val returnOpaque = BindingError(handle, selfEdges, true)
                    return returnOpaque.err()
                }
            } finally {
                certPemSliceMemory.close()
                keyPemSliceMemory.close()
            }
        }
        @JvmStatic

        fun fromDer(certDer: UByteArray, keyDer: UByteArray): Result<InvoiceSigner> {
            val certDerSliceMemory = PrimitiveArrayTools.borrow(certDer)
            val keyDerSliceMemory = PrimitiveArrayTools.borrow(keyDer)

            val returnVal = lib.fatoora_InvoiceSigner_from_der(certDerSliceMemory.slice, keyDerSliceMemory.slice);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal
                    val returnOpaque = InvoiceSigner(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    val selfEdges: List<Any> = listOf()
                    val handle = returnVal.getNativeErr()!!
                    val returnOpaque = BindingError(handle, selfEdges, true)
                    return returnOpaque.err()
                }
            } finally {
                certDerSliceMemory.close()
                keyDerSliceMemory.close()
            }
        }
        @JvmStatic

        /**
         * Combine a certificate with its private key; rejects a key that does not match.
         */
        fun new_(certificate: Certificate, key: SigningKey): Result<InvoiceSigner> {

            val returnVal = lib.fatoora_InvoiceSigner_new(certificate.handle, key.handle);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal
                val returnOpaque = InvoiceSigner(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                val selfEdges: List<Any> = listOf()
                val handle = returnVal.getNativeErr()!!
                val returnOpaque = BindingError(handle, selfEdges, true)
                return returnOpaque.err()
            }
        }
    }

    /**
     * The signing certificate.
     */
    fun certificate(): Certificate {

        val returnVal = lib.fatoora_InvoiceSigner_certificate(handle);
        val selfEdges: List<Any> = listOf()
        val handle = returnVal
        val returnOpaque = Certificate(handle, selfEdges, true)
        return returnOpaque
    }

    fun sign(invoice: FinalizedInvoice): Result<SignedInvoice> {

        val returnVal = lib.fatoora_InvoiceSigner_sign(handle, invoice.handle /* note this is a mutable reference. Think carefully about using, especially concurrently */);
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {
            val selfEdges: List<Any> = listOf()
            val handle = nativeOkVal
            val returnOpaque = SignedInvoice(handle, selfEdges, true)
            return returnOpaque.ok()
        } else {
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

    /**
     * `sign` at a time that you give (RFC 3339) instead of the time of the system
     * clock. The certificate must be valid at that time, and it is the signing time in
     * the invoice. For an application that decides with another clock, such as its
     * database, and for tests. JavaScript's `sign` passes the time of the host,
     * because WASM has no clock.
     */
    fun signAt(invoice: FinalizedInvoice, signingTime: String): Result<SignedInvoice> {
        val signingTimeSliceMemory = PrimitiveArrayTools.borrowUtf8(signingTime)

        val returnVal = lib.fatoora_InvoiceSigner_sign_at(handle, invoice.handle /* note this is a mutable reference. Think carefully about using, especially concurrently */, signingTimeSliceMemory.slice);
        try {
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal
                val returnOpaque = SignedInvoice(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                val selfEdges: List<Any> = listOf()
                val handle = returnVal.getNativeErr()!!
                val returnOpaque = BindingError(handle, selfEdges, true)
                return returnOpaque.err()
            }
        } finally {
            signingTimeSliceMemory.close()
        }
    }

    fun signXml(xml: String): Result<String> {
        val xmlSliceMemory = PrimitiveArrayTools.borrowUtf8(xml)
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_InvoiceSigner_sign_xml(handle, xmlSliceMemory.slice, write);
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

    /**
     * `sign_xml` at a time that you give (RFC 3339) instead of the time of the system
     * clock. The certificate must be valid at that time, and it is the signing time in
     * the invoice. For an application that decides with another clock, such as its
     * database, and for tests. JavaScript's `sign_xml` passes the time of the host,
     * because WASM has no clock.
     */
    fun signXmlAt(xml: String, signingTime: String): Result<String> {
        val xmlSliceMemory = PrimitiveArrayTools.borrowUtf8(xml)
        val signingTimeSliceMemory = PrimitiveArrayTools.borrowUtf8(signingTime)
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_InvoiceSigner_sign_xml_at(handle, xmlSliceMemory.slice, signingTimeSliceMemory.slice, write);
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
            signingTimeSliceMemory.close()
        }
    }

}
