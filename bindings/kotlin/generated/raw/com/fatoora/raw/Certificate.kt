package com.fatoora.raw;
import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface CertificateLib: Library {
    fun fatoora_Certificate_destroy(handle: Pointer)
    fun fatoora_Certificate_from_pem(pem: Slice): ResultPointerPointer
    fun fatoora_Certificate_from_der(der: Slice): ResultPointerPointer
    fun fatoora_Certificate_from_binary_security_token(token: Slice): ResultPointerPointer
    fun fatoora_Certificate_to_der(handle: Pointer): Pointer
    fun fatoora_Certificate_to_pem(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_Certificate_subject(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_Certificate_issuer(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_Certificate_serial_number(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_Certificate_not_before(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_Certificate_not_after(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_Certificate_vat_number(handle: Pointer, write: Pointer): OptionUnit
    fun fatoora_Certificate_invoice_types(handle: Pointer, write: Pointer): OptionUnit
    fun fatoora_Certificate_permits_standard_invoices(handle: Pointer): Byte
    fun fatoora_Certificate_permits_simplified_invoices(handle: Pointer): Byte
    fun fatoora_Certificate_public_key_spki_der(handle: Pointer): Pointer
    fun fatoora_Certificate_public_key(handle: Pointer): ResultPointerPointer
}
/**
 * One X.509 certificate, such as a ZATCA CSID.
 */
class Certificate internal constructor (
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
            lib.fatoora_Certificate_destroy(handle)
    }

    companion object {
        internal val libClass: Class<CertificateLib> = CertificateLib::class.java
        internal val lib: CertificateLib = Native.load("fatoora_ffi", libClass)
        @JvmStatic

        fun fromPem(pem: String): Result<Certificate> {
            val pemSliceMemory = PrimitiveArrayTools.borrowUtf8(pem)

            val returnVal = lib.fatoora_Certificate_from_pem(pemSliceMemory.slice);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal
                    val returnOpaque = Certificate(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    val selfEdges: List<Any> = listOf()
                    val handle = returnVal.getNativeErr()!!
                    val returnOpaque = BindingError(handle, selfEdges, true)
                    return returnOpaque.err()
                }
            } finally {
                pemSliceMemory.close()
            }
        }
        @JvmStatic

        fun fromDer(der: UByteArray): Result<Certificate> {
            val derSliceMemory = PrimitiveArrayTools.borrow(der)

            val returnVal = lib.fatoora_Certificate_from_der(derSliceMemory.slice);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal
                    val returnOpaque = Certificate(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    val selfEdges: List<Any> = listOf()
                    val handle = returnVal.getNativeErr()!!
                    val returnOpaque = BindingError(handle, selfEdges, true)
                    return returnOpaque.err()
                }
            } finally {
                derSliceMemory.close()
            }
        }
        @JvmStatic

        /**
         * Read the certificate in a stored `binarySecurityToken`, which ZATCA encodes in
         * Base64 twice. Any other form is an error. With credentials, use their `certificate`.
         */
        fun fromBinarySecurityToken(token: String): Result<Certificate> {
            val tokenSliceMemory = PrimitiveArrayTools.borrowUtf8(token)

            val returnVal = lib.fatoora_Certificate_from_binary_security_token(tokenSliceMemory.slice);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal
                    val returnOpaque = Certificate(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    val selfEdges: List<Any> = listOf()
                    val handle = returnVal.getNativeErr()!!
                    val returnOpaque = BindingError(handle, selfEdges, true)
                    return returnOpaque.err()
                }
            } finally {
                tokenSliceMemory.close()
            }
        }
    }

    fun toDer(): Bytes {

        val returnVal = lib.fatoora_Certificate_to_der(handle);
        val selfEdges: List<Any> = listOf()
        val handle = returnVal
        val returnOpaque = Bytes(handle, selfEdges, true)
        return returnOpaque
    }

    fun toPem(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_Certificate_to_pem(handle, write);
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

    /**
     * Subject distinguished name (RFC 4514).
     */
    fun subject(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_Certificate_subject(handle, write);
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

    /**
     * Issuer distinguished name (RFC 4514).
     */
    fun issuer(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_Certificate_issuer(handle, write);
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

    /**
     * Serial number in decimal.
     */
    fun serialNumber(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_Certificate_serial_number(handle, write);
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

    /**
     * Start of the validity period, RFC 3339 in UTC.
     */
    fun notBefore(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_Certificate_not_before(handle, write);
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

    /**
     * End of the validity period (inclusive), RFC 3339 in UTC.
     */
    fun notAfter(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_Certificate_not_after(handle, write);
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

    /**
     * VAT registration number from the SAN directory name `UID`, if present.
     */
    fun vatNumber(): String? {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_Certificate_vat_number(handle, write);

        if (returnVal.option() == null) {
            DW.lib.diplomat_buffer_write_destroy(write)
            return null
        }

        val returnString = DW.writeToString(write)
        return returnString

    }

    /**
     * Invoice-type flags from the SAN directory name `title`, such as `1100`, if present.
     */
    fun invoiceTypes(): String? {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_Certificate_invoice_types(handle, write);

        if (returnVal.option() == null) {
            DW.lib.diplomat_buffer_write_destroy(write)
            return null
        }

        val returnString = DW.writeToString(write)
        return returnString

    }

    fun permitsStandardInvoices(): Boolean {

        val returnVal = lib.fatoora_Certificate_permits_standard_invoices(handle);
        return (returnVal > 0)
    }

    fun permitsSimplifiedInvoices(): Boolean {

        val returnVal = lib.fatoora_Certificate_permits_simplified_invoices(handle);
        return (returnVal > 0)
    }

    /**
     * The DER `SubjectPublicKeyInfo` of the key, whatever kind of key it is. Two
     * certificates have the same key when these bytes are the same. `public_key` only
     * reads a secp256k1 key; the certificate on a cleared invoice can have another kind.
     */
    fun publicKeySpkiDer(): Bytes {

        val returnVal = lib.fatoora_Certificate_public_key_spki_der(handle);
        val selfEdges: List<Any> = listOf()
        val handle = returnVal
        val returnOpaque = Bytes(handle, selfEdges, true)
        return returnOpaque
    }

    /**
     * The public key. An error if it is not a secp256k1 key.
     */
    fun publicKey(): Result<PublicKey> {

        val returnVal = lib.fatoora_Certificate_public_key(handle);
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {
            val selfEdges: List<Any> = listOf()
            val handle = nativeOkVal
            val returnOpaque = PublicKey(handle, selfEdges, true)
            return returnOpaque.ok()
        } else {
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

}
