package com.fatoora.raw;
import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface SignedInvoiceLib: Library {
    fun fatoora_SignedInvoice_destroy(handle: Pointer)
    fun fatoora_SignedInvoice_from_xml(value: Slice): ResultPointerPointer
    fun fatoora_SignedInvoice_from_file(value: Slice): ResultPointerPointer
    fun fatoora_SignedInvoice_from_submission_json(json: Slice): ResultPointerPointer
    fun fatoora_SignedInvoice_data(handle: Pointer): ResultPointerPointer
    fun fatoora_SignedInvoice_totals(handle: Pointer): ResultPointerPointer
    fun fatoora_SignedInvoice_ensure_chain_position(handle: Pointer, position: Pointer): ResultUnitPointer
    fun fatoora_SignedInvoice_validate_for_issuance(handle: Pointer, position: Pointer, evaluatedAt: OptionSlice): ResultPointerPointer
    fun fatoora_SignedInvoice_compute_invoice_hash(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_SignedInvoice_hash(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_SignedInvoice_xml(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_SignedInvoice_qr_code(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_SignedInvoice_signature(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_SignedInvoice_public_key(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_SignedInvoice_invoice_hash(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_SignedInvoice_to_xml_base64(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_SignedInvoice_to_submission_json(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_SignedInvoice_issuer(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_SignedInvoice_serial(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_SignedInvoice_cert_hash(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_SignedInvoice_signed_props_hash(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_SignedInvoice_signing_time(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_SignedInvoice_zatca_key_signature_present(handle: Pointer): ResultBytePointer
    fun fatoora_SignedInvoice_zatca_key_signature(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_SignedInvoice_into_xml(handle: Pointer, write: Pointer): ResultUnitPointer
}

class SignedInvoice internal constructor (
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
            lib.fatoora_SignedInvoice_destroy(handle)
    }

    companion object {
        internal val libClass: Class<SignedInvoiceLib> = SignedInvoiceLib::class.java
        internal val lib: SignedInvoiceLib = Native.load("fatoora_ffi", libClass)
        @JvmStatic

        fun fromXml(value: String): Result<SignedInvoice> {
            val valueSliceMemory = PrimitiveArrayTools.borrowUtf8(value)

            val returnVal = lib.fatoora_SignedInvoice_from_xml(valueSliceMemory.slice);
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
                valueSliceMemory.close()
            }
        }
        @JvmStatic

        fun fromFile(value: String): Result<SignedInvoice> {
            val valueSliceMemory = PrimitiveArrayTools.borrowUtf8(value)

            val returnVal = lib.fatoora_SignedInvoice_from_file(valueSliceMemory.slice);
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
                valueSliceMemory.close()
            }
        }
        @JvmStatic

        /**
         * Read a signed invoice from its submission JSON, as version 0.5.0 or later wrote it,
         * here or with `fatoora invoice-request`. The invoice keeps the exact XML and passes the
         * same checks as signed XML. The UUID and the hash in the JSON must be those of the XML.
         * Changes that the invoice hash leaves out, such as other line endings or comments, are
         * not noticed.
         */
        fun fromSubmissionJson(json: String): Result<SignedInvoice> {
            val jsonSliceMemory = PrimitiveArrayTools.borrowUtf8(json)

            val returnVal = lib.fatoora_SignedInvoice_from_submission_json(jsonSliceMemory.slice);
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
                jsonSliceMemory.close()
            }
        }
    }

    fun data(): Result<InvoiceData> {

        val returnVal = lib.fatoora_SignedInvoice_data(handle);
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {
            val selfEdges: List<Any> = listOf()
            val handle = nativeOkVal
            val returnOpaque = InvoiceData(handle, selfEdges, true)
            return returnOpaque.ok()
        } else {
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

    fun totals(): Result<InvoiceTotals> {

        val returnVal = lib.fatoora_SignedInvoice_totals(handle);
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {
            val selfEdges: List<Any> = listOf()
            val handle = nativeOkVal
            val returnOpaque = InvoiceTotals(handle, selfEdges, true)
            return returnOpaque.ok()
        } else {
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

    /**
     * Fail unless the invoice has the position's counter and previous hash.
     *
     * The error has an issue for each value that differs. Nothing else is checked.
     */
    fun ensureChainPosition(position: ChainPosition): Result<Unit> {

        val returnVal = lib.fatoora_SignedInvoice_ensure_chain_position(handle, position.handle);
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {
            return Unit.ok()
        } else {
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

    /**
     * Check the invoice strictly, as the last step before you issue and send it.
     *
     * Runs every stage of the local ZATCA profile that applies, and checks that the invoice
     * has the counter and previous hash of `position`, and that the signing certificate
     * has the VAT number of the seller (the buyer, if self-billed), permits this type of
     * invoice and is within its validity period. A certificate that states no VAT number
     * or no invoice types gives a warning.
     *
     * Fails with a validation error if a check finds an error. The error has every
     * finding and the report.
     *
     * `evaluated_at` is the RFC 3339 time for the time-dependent rules and the
     * certificate, now if absent. Success does not mean that ZATCA accepts the invoice.
     */
    fun validateForIssuance(position: ChainPosition, evaluatedAt: String?): Result<LocallyValidatedInvoice> {
        val evaluatedAtSliceMemory = evaluatedAt?.let { PrimitiveArrayTools.borrowUtf8(it) }

        val returnVal = lib.fatoora_SignedInvoice_validate_for_issuance(handle, position.handle, evaluatedAtSliceMemory?.let { OptionSlice.some(it.slice) } ?: OptionSlice.none());
        try {
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal
                val returnOpaque = LocallyValidatedInvoice(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                val selfEdges: List<Any> = listOf()
                val handle = returnVal.getNativeErr()!!
                val returnOpaque = BindingError(handle, selfEdges, true)
                return returnOpaque.err()
            }
        } finally {
            evaluatedAtSliceMemory?.close()
        }
    }

    /**
     * The Base64 invoice hash, calculated from the signed XML on each call. It always
     * equals the stored hash, which needs no calculation.
     */
    fun computeInvoiceHash(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_SignedInvoice_compute_invoice_hash(handle, write);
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
     * Deprecated: the former name of `compute_invoice_hash`.
     */
    fun hash(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_SignedInvoice_hash(handle, write);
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

    fun xml(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_SignedInvoice_xml(handle, write);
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

    fun qrCode(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_SignedInvoice_qr_code(handle, write);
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

    fun signature(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_SignedInvoice_signature(handle, write);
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
     * The public key of the signing certificate as Base64 DER text, not a `PublicKey`.
     */
    fun publicKey(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_SignedInvoice_public_key(handle, write);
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
     * The Base64 invoice hash stored in the signed XML. The next invoice needs it as its
     * previous invoice hash. Signing and reading signed XML fail unless it matches the
     * content. ZATCA's clearance does not change it.
     */
    fun invoiceHash(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_SignedInvoice_invoice_hash(handle, write);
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

    fun toXmlBase64(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_SignedInvoice_to_xml_base64(handle, write);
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
     * The JSON body that ZATCA receives when the invoice is reported, cleared or checked for
     * compliance: the invoice hash, the UUID and the exact signed XML in Base64. It has no
     * credentials, but it does contain the whole invoice, so do not log it. The order of the
     * fields and the spacing may change between versions of this library.
     */
    fun toSubmissionJson(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_SignedInvoice_to_submission_json(handle, write);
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

    fun issuer(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_SignedInvoice_issuer(handle, write);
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

    fun serial(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_SignedInvoice_serial(handle, write);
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

    fun certHash(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_SignedInvoice_cert_hash(handle, write);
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

    fun signedPropsHash(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_SignedInvoice_signed_props_hash(handle, write);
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

    fun signingTime(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_SignedInvoice_signing_time(handle, write);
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
     * Whether the invoice carries a ZATCA key signature.
     */
    fun zatcaKeySignaturePresent(): Result<Boolean> {

        val returnVal = lib.fatoora_SignedInvoice_zatca_key_signature_present(handle);
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {
            return (nativeOkVal > 0).ok()
        } else {
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

    /**
     * Base64 signature value of the signing certificate, or null when absent.
     */
    fun zatcaKeySignature(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_SignedInvoice_zatca_key_signature(handle, write);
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

    fun intoXml(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_SignedInvoice_into_xml(handle, write);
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
