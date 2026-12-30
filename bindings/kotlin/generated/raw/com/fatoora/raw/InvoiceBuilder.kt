package com.fatoora.raw;
import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface InvoiceBuilderLib: Library {
    fun fatoora_InvoiceBuilder_destroy(handle: Pointer)
    fun fatoora_InvoiceBuilder_add_seller_identifier(handle: Pointer, value: Slice, scheme: OptionSlice): ResultUnitPointer
    fun fatoora_InvoiceBuilder_add_buyer_identifier(handle: Pointer, value: Slice, scheme: OptionSlice): ResultUnitPointer
    fun fatoora_InvoiceBuilder_add_vat_breakdown(handle: Pointer, value: Pointer): ResultUnitPointer
    fun fatoora_InvoiceBuilder_add_payment_means(handle: Pointer, value: Pointer): ResultUnitPointer
    fun fatoora_InvoiceBuilder_add_note(handle: Pointer, language: OptionSlice, value: Slice): ResultUnitPointer
    fun fatoora_InvoiceBuilder_add_allowance(handle: Pointer, value: Pointer, category: Int, rate: Slice, exemption: Pointer): ResultUnitPointer
    fun fatoora_InvoiceBuilder_add_charge(handle: Pointer, value: Pointer, category: Int, rate: Slice, exemption: Pointer): ResultUnitPointer
    fun fatoora_InvoiceBuilder_set_buyer_without_address(handle: Pointer, name: Slice, vatId: OptionSlice, otherId: OptionSlice, scheme: OptionSlice): ResultUnitPointer
    fun fatoora_InvoiceBuilder_new_with_reference(kind: Int, subtype: Int, reference: Pointer, reason: Slice): ResultPointerPointer
    fun fatoora_InvoiceBuilder_set_payment_instruction(handle: Pointer, instruction: Slice): ResultUnitPointer
    fun fatoora_InvoiceBuilder_set_prepaid_amount(handle: Pointer, amount: Slice): ResultUnitPointer
    fun fatoora_InvoiceBuilder_set_payable_rounding_amount(handle: Pointer, amount: Slice): ResultUnitPointer
    fun fatoora_InvoiceBuilder_set_delivery(handle: Pointer, actual: OptionSlice, latest: OptionSlice): ResultUnitPointer
    fun fatoora_InvoiceBuilder_set_tax_currency(handle: Pointer, currency: Slice, amount: Slice): ResultUnitPointer
    fun fatoora_InvoiceBuilder_add_tax_exemption(handle: Pointer, category: Int, rate: Slice, exemption: Pointer): ResultUnitPointer
    fun fatoora_InvoiceBuilder_add_adjustment(handle: Pointer, adjustment: Pointer): ResultUnitPointer
    fun fatoora_InvoiceBuilder_add_item(handle: Pointer, item: Pointer): ResultUnitPointer
    fun fatoora_InvoiceBuilder_new(kind: Int, subtype: Int, originalId: OptionSlice, originalUuid: OptionSlice, originalDate: OptionSlice, reason: OptionSlice): ResultPointerPointer
    fun fatoora_InvoiceBuilder_add_billing_reference(handle: Pointer, value: Pointer): ResultUnitPointer
    fun fatoora_InvoiceBuilder_set_purchase_order_id(handle: Pointer, value: Slice): ResultUnitPointer
    fun fatoora_InvoiceBuilder_set_contract_id(handle: Pointer, value: Slice): ResultUnitPointer
    fun fatoora_InvoiceBuilder_set_id(handle: Pointer, value: Slice): ResultUnitPointer
    fun fatoora_InvoiceBuilder_set_uuid(handle: Pointer, value: Slice): ResultUnitPointer
    fun fatoora_InvoiceBuilder_set_issue_datetime(handle: Pointer, value: Slice): ResultUnitPointer
    fun fatoora_InvoiceBuilder_set_issue_datetime_rfc3339(handle: Pointer, value: Slice): ResultUnitPointer
    fun fatoora_InvoiceBuilder_set_currency(handle: Pointer, value: Slice): ResultUnitPointer
    fun fatoora_InvoiceBuilder_set_previous_invoice_hash(handle: Pointer, value: Slice): ResultUnitPointer
    fun fatoora_InvoiceBuilder_set_invoice_counter(handle: Pointer, value: FFIUint64): ResultUnitPointer
    fun fatoora_InvoiceBuilder_set_chain_position(handle: Pointer, value: Pointer): ResultUnitPointer
    fun fatoora_InvoiceBuilder_set_vat_category(handle: Pointer, value: Int): ResultUnitPointer
    fun fatoora_InvoiceBuilder_set_flags(handle: Pointer, value: FFIUint8): ResultUnitPointer
    fun fatoora_InvoiceBuilder_set_seller(handle: Pointer, name: Slice, address: Pointer, vatId: Slice, otherId: OptionSlice, scheme: OptionSlice): ResultUnitPointer
    fun fatoora_InvoiceBuilder_set_buyer(handle: Pointer, name: Slice, address: Pointer, vatId: OptionSlice, otherId: OptionSlice, scheme: OptionSlice): ResultUnitPointer
    fun fatoora_InvoiceBuilder_add_line_item(handle: Pointer, description: Slice, quantity: Slice, unitCode: Slice, unitPrice: Slice, vatRate: Slice, category: Int): ResultUnitPointer
    fun fatoora_InvoiceBuilder_build(handle: Pointer): ResultPointerPointer
}

class InvoiceBuilder internal constructor (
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
            lib.fatoora_InvoiceBuilder_destroy(handle)
    }

    companion object {
        internal val libClass: Class<InvoiceBuilderLib> = InvoiceBuilderLib::class.java
        internal val lib: InvoiceBuilderLib = Native.load("fatoora_ffi", libClass)
        @JvmStatic

        /**
         * Construct a credit or debit note with a complete billing reference.
         */
        fun newWithReference(kind: InvoiceTypeKind, subtype: InvoiceSubType, reference: OriginalInvoiceRef, reason: String): Result<InvoiceBuilder> {
            val reasonSliceMemory = PrimitiveArrayTools.borrowUtf8(reason)

            val returnVal = lib.fatoora_InvoiceBuilder_new_with_reference(kind.toNative(), subtype.toNative(), reference.handle, reasonSliceMemory.slice);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal
                    val returnOpaque = InvoiceBuilder(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    val selfEdges: List<Any> = listOf()
                    val handle = returnVal.getNativeErr()!!
                    val returnOpaque = BindingError(handle, selfEdges, true)
                    return returnOpaque.err()
                }
            } finally {
                reasonSliceMemory.close()
            }
        }
        @JvmStatic

        fun new_(kind: InvoiceTypeKind, subtype: InvoiceSubType, originalId: String?, originalUuid: String?, originalDate: String?, reason: String?): Result<InvoiceBuilder> {
            val originalIdSliceMemory = originalId?.let { PrimitiveArrayTools.borrowUtf8(it) }
            val originalUuidSliceMemory = originalUuid?.let { PrimitiveArrayTools.borrowUtf8(it) }
            val originalDateSliceMemory = originalDate?.let { PrimitiveArrayTools.borrowUtf8(it) }
            val reasonSliceMemory = reason?.let { PrimitiveArrayTools.borrowUtf8(it) }

            val returnVal = lib.fatoora_InvoiceBuilder_new(kind.toNative(), subtype.toNative(), originalIdSliceMemory?.let { OptionSlice.some(it.slice) } ?: OptionSlice.none(), originalUuidSliceMemory?.let { OptionSlice.some(it.slice) } ?: OptionSlice.none(), originalDateSliceMemory?.let { OptionSlice.some(it.slice) } ?: OptionSlice.none(), reasonSliceMemory?.let { OptionSlice.some(it.slice) } ?: OptionSlice.none());
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal
                    val returnOpaque = InvoiceBuilder(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    val selfEdges: List<Any> = listOf()
                    val handle = returnVal.getNativeErr()!!
                    val returnOpaque = BindingError(handle, selfEdges, true)
                    return returnOpaque.err()
                }
            } finally {
                originalIdSliceMemory?.close()
                originalUuidSliceMemory?.close()
                originalDateSliceMemory?.close()
                reasonSliceMemory?.close()
            }
        }
    }

    /**
     * Add another identifier to the seller that is set.
     *
     * It belongs to that seller: setting the seller again replaces it too.
     * Fails if no seller is set yet.
     */
    fun addSellerIdentifier(value: String, scheme: String?): Result<Unit> {
        val valueSliceMemory = PrimitiveArrayTools.borrowUtf8(value)
        val schemeSliceMemory = scheme?.let { PrimitiveArrayTools.borrowUtf8(it) }

        val returnVal = lib.fatoora_InvoiceBuilder_add_seller_identifier(handle, valueSliceMemory.slice, schemeSliceMemory?.let { OptionSlice.some(it.slice) } ?: OptionSlice.none());
        try {
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                return Unit.ok()
            } else {
                val selfEdges: List<Any> = listOf()
                val handle = returnVal.getNativeErr()!!
                val returnOpaque = BindingError(handle, selfEdges, true)
                return returnOpaque.err()
            }
        } finally {
            valueSliceMemory.close()
            schemeSliceMemory?.close()
        }
    }

    /**
     * Add another identifier to the buyer that is set.
     *
     * It belongs to that buyer: setting the buyer again replaces it too.
     * Fails if no buyer is set yet.
     */
    fun addBuyerIdentifier(value: String, scheme: String?): Result<Unit> {
        val valueSliceMemory = PrimitiveArrayTools.borrowUtf8(value)
        val schemeSliceMemory = scheme?.let { PrimitiveArrayTools.borrowUtf8(it) }

        val returnVal = lib.fatoora_InvoiceBuilder_add_buyer_identifier(handle, valueSliceMemory.slice, schemeSliceMemory?.let { OptionSlice.some(it.slice) } ?: OptionSlice.none());
        try {
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                return Unit.ok()
            } else {
                val selfEdges: List<Any> = listOf()
                val handle = returnVal.getNativeErr()!!
                val returnOpaque = BindingError(handle, selfEdges, true)
                return returnOpaque.err()
            }
        } finally {
            valueSliceMemory.close()
            schemeSliceMemory?.close()
        }
    }

    fun addVatBreakdown(value: VatBreakdown): Result<Unit> {

        val returnVal = lib.fatoora_InvoiceBuilder_add_vat_breakdown(handle, value.handle);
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

    fun addPaymentMeans(value: PaymentMeans): Result<Unit> {

        val returnVal = lib.fatoora_InvoiceBuilder_add_payment_means(handle, value.handle);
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

    fun addNote(language: String?, value: String): Result<Unit> {
        val languageSliceMemory = language?.let { PrimitiveArrayTools.borrowUtf8(it) }
        val valueSliceMemory = PrimitiveArrayTools.borrowUtf8(value)

        val returnVal = lib.fatoora_InvoiceBuilder_add_note(handle, languageSliceMemory?.let { OptionSlice.some(it.slice) } ?: OptionSlice.none(), valueSliceMemory.slice);
        try {
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                return Unit.ok()
            } else {
                val selfEdges: List<Any> = listOf()
                val handle = returnVal.getNativeErr()!!
                val returnOpaque = BindingError(handle, selfEdges, true)
                return returnOpaque.err()
            }
        } finally {
            languageSliceMemory?.close()
            valueSliceMemory.close()
        }
    }

    /**
     * Append a document-level allowance (discount), mirroring core `InvoiceBuilder::allowance`.
     */
    fun addAllowance(value: Adjustment, category: VatCategory, rate: String, exemption: TaxExemption): Result<Unit> {
        val rateSliceMemory = PrimitiveArrayTools.borrowUtf8(rate)

        val returnVal = lib.fatoora_InvoiceBuilder_add_allowance(handle, value.handle, category.toNative(), rateSliceMemory.slice, exemption.handle);
        try {
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                return Unit.ok()
            } else {
                val selfEdges: List<Any> = listOf()
                val handle = returnVal.getNativeErr()!!
                val returnOpaque = BindingError(handle, selfEdges, true)
                return returnOpaque.err()
            }
        } finally {
            rateSliceMemory.close()
        }
    }

    /**
     * Append a document-level charge, mirroring core `InvoiceBuilder::charge`.
     */
    fun addCharge(value: Adjustment, category: VatCategory, rate: String, exemption: TaxExemption): Result<Unit> {
        val rateSliceMemory = PrimitiveArrayTools.borrowUtf8(rate)

        val returnVal = lib.fatoora_InvoiceBuilder_add_charge(handle, value.handle, category.toNative(), rateSliceMemory.slice, exemption.handle);
        try {
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                return Unit.ok()
            } else {
                val selfEdges: List<Any> = listOf()
                val handle = returnVal.getNativeErr()!!
                val returnOpaque = BindingError(handle, selfEdges, true)
                return returnOpaque.err()
            }
        } finally {
            rateSliceMemory.close()
        }
    }

    fun setBuyerWithoutAddress(name: String, vatId: String?, otherId: String?, scheme: String?): Result<Unit> {
        val nameSliceMemory = PrimitiveArrayTools.borrowUtf8(name)
        val vatIdSliceMemory = vatId?.let { PrimitiveArrayTools.borrowUtf8(it) }
        val otherIdSliceMemory = otherId?.let { PrimitiveArrayTools.borrowUtf8(it) }
        val schemeSliceMemory = scheme?.let { PrimitiveArrayTools.borrowUtf8(it) }

        val returnVal = lib.fatoora_InvoiceBuilder_set_buyer_without_address(handle, nameSliceMemory.slice, vatIdSliceMemory?.let { OptionSlice.some(it.slice) } ?: OptionSlice.none(), otherIdSliceMemory?.let { OptionSlice.some(it.slice) } ?: OptionSlice.none(), schemeSliceMemory?.let { OptionSlice.some(it.slice) } ?: OptionSlice.none());
        try {
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                return Unit.ok()
            } else {
                val selfEdges: List<Any> = listOf()
                val handle = returnVal.getNativeErr()!!
                val returnOpaque = BindingError(handle, selfEdges, true)
                return returnOpaque.err()
            }
        } finally {
            nameSliceMemory.close()
            vatIdSliceMemory?.close()
            otherIdSliceMemory?.close()
            schemeSliceMemory?.close()
        }
    }

    /**
     * Sets the reason for a credit or debit note: the first note of every payment means,
     * as ZATCA wants a note on each one (BR-KSA-17). In other invoices it only goes on the
     * first payment means. The payment means can be added before or after this call, and
     * their own notes follow. If a payment means already starts with the same text, it is
     * not repeated there. Replaces the note of an earlier call and the reason given to the
     * constructor, but no note of a payment means.
     */
    fun setPaymentInstruction(instruction: String): Result<Unit> {
        val instructionSliceMemory = PrimitiveArrayTools.borrowUtf8(instruction)

        val returnVal = lib.fatoora_InvoiceBuilder_set_payment_instruction(handle, instructionSliceMemory.slice);
        try {
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                return Unit.ok()
            } else {
                val selfEdges: List<Any> = listOf()
                val handle = returnVal.getNativeErr()!!
                val returnOpaque = BindingError(handle, selfEdges, true)
                return returnOpaque.err()
            }
        } finally {
            instructionSliceMemory.close()
        }
    }

    /**
     * Sets the prepaid amount, which reduces the amount to pay. Not needed with prepayment
     * lines: building adds up what they state. An amount that is set, also zero, must be
     * equal to that sum.
     */
    fun setPrepaidAmount(amount: String): Result<Unit> {
        val amountSliceMemory = PrimitiveArrayTools.borrowUtf8(amount)

        val returnVal = lib.fatoora_InvoiceBuilder_set_prepaid_amount(handle, amountSliceMemory.slice);
        try {
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                return Unit.ok()
            } else {
                val selfEdges: List<Any> = listOf()
                val handle = returnVal.getNativeErr()!!
                val returnOpaque = BindingError(handle, selfEdges, true)
                return returnOpaque.err()
            }
        } finally {
            amountSliceMemory.close()
        }
    }

    fun setPayableRoundingAmount(amount: String): Result<Unit> {
        val amountSliceMemory = PrimitiveArrayTools.borrowUtf8(amount)

        val returnVal = lib.fatoora_InvoiceBuilder_set_payable_rounding_amount(handle, amountSliceMemory.slice);
        try {
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                return Unit.ok()
            } else {
                val selfEdges: List<Any> = listOf()
                val handle = returnVal.getNativeErr()!!
                val returnOpaque = BindingError(handle, selfEdges, true)
                return returnOpaque.err()
            }
        } finally {
            amountSliceMemory.close()
        }
    }

    fun setDelivery(actual: String?, latest: String?): Result<Unit> {
        val actualSliceMemory = actual?.let { PrimitiveArrayTools.borrowUtf8(it) }
        val latestSliceMemory = latest?.let { PrimitiveArrayTools.borrowUtf8(it) }

        val returnVal = lib.fatoora_InvoiceBuilder_set_delivery(handle, actualSliceMemory?.let { OptionSlice.some(it.slice) } ?: OptionSlice.none(), latestSliceMemory?.let { OptionSlice.some(it.slice) } ?: OptionSlice.none());
        try {
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                return Unit.ok()
            } else {
                val selfEdges: List<Any> = listOf()
                val handle = returnVal.getNativeErr()!!
                val returnOpaque = BindingError(handle, selfEdges, true)
                return returnOpaque.err()
            }
        } finally {
            actualSliceMemory?.close()
            latestSliceMemory?.close()
        }
    }

    fun setTaxCurrency(currency: String, amount: String): Result<Unit> {
        val currencySliceMemory = PrimitiveArrayTools.borrowUtf8(currency)
        val amountSliceMemory = PrimitiveArrayTools.borrowUtf8(amount)

        val returnVal = lib.fatoora_InvoiceBuilder_set_tax_currency(handle, currencySliceMemory.slice, amountSliceMemory.slice);
        try {
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                return Unit.ok()
            } else {
                val selfEdges: List<Any> = listOf()
                val handle = returnVal.getNativeErr()!!
                val returnOpaque = BindingError(handle, selfEdges, true)
                return returnOpaque.err()
            }
        } finally {
            currencySliceMemory.close()
            amountSliceMemory.close()
        }
    }

    fun addTaxExemption(category: VatCategory, rate: String, exemption: TaxExemption): Result<Unit> {
        val rateSliceMemory = PrimitiveArrayTools.borrowUtf8(rate)

        val returnVal = lib.fatoora_InvoiceBuilder_add_tax_exemption(handle, category.toNative(), rateSliceMemory.slice, exemption.handle);
        try {
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                return Unit.ok()
            } else {
                val selfEdges: List<Any> = listOf()
                val handle = returnVal.getNativeErr()!!
                val returnOpaque = BindingError(handle, selfEdges, true)
                return returnOpaque.err()
            }
        } finally {
            rateSliceMemory.close()
        }
    }

    fun addAdjustment(adjustment: AllowanceCharge): Result<Unit> {

        val returnVal = lib.fatoora_InvoiceBuilder_add_adjustment(handle, adjustment.handle);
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

    fun addItem(item: InvoiceLineItem): Result<Unit> {

        val returnVal = lib.fatoora_InvoiceBuilder_add_item(handle, item.handle);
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

    fun addBillingReference(value: OriginalInvoiceRef): Result<Unit> {

        val returnVal = lib.fatoora_InvoiceBuilder_add_billing_reference(handle, value.handle);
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

    fun setPurchaseOrderId(value: String): Result<Unit> {
        val valueSliceMemory = PrimitiveArrayTools.borrowUtf8(value)

        val returnVal = lib.fatoora_InvoiceBuilder_set_purchase_order_id(handle, valueSliceMemory.slice);
        try {
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                return Unit.ok()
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

    fun setContractId(value: String): Result<Unit> {
        val valueSliceMemory = PrimitiveArrayTools.borrowUtf8(value)

        val returnVal = lib.fatoora_InvoiceBuilder_set_contract_id(handle, valueSliceMemory.slice);
        try {
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                return Unit.ok()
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

    fun setId(value: String): Result<Unit> {
        val valueSliceMemory = PrimitiveArrayTools.borrowUtf8(value)

        val returnVal = lib.fatoora_InvoiceBuilder_set_id(handle, valueSliceMemory.slice);
        try {
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                return Unit.ok()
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

    fun setUuid(value: String): Result<Unit> {
        val valueSliceMemory = PrimitiveArrayTools.borrowUtf8(value)

        val returnVal = lib.fatoora_InvoiceBuilder_set_uuid(handle, valueSliceMemory.slice);
        try {
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                return Unit.ok()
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

    /**
     * Sets the issue time: `YYYY-MM-DDTHH:MM:SS` in Riyadh time, or with a final `Z` in
     * UTC. The invoice states the same clock. Between 00:00 and 03:00 in Riyadh, the UTC
     * date is the day before, which can be in another tax period. Riyadh time can also end
     * with `+03:00`; another offset is an error.
     */
    fun setIssueDatetime(value: String): Result<Unit> {
        val valueSliceMemory = PrimitiveArrayTools.borrowUtf8(value)

        val returnVal = lib.fatoora_InvoiceBuilder_set_issue_datetime(handle, valueSliceMemory.slice);
        try {
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                return Unit.ok()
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

    /**
     * `set_issue_datetime` for a time type of the language, as RFC 3339 text with any
     * offset and fraction. The invoice states it in Riyadh time and whole seconds: a
     * fraction of a second is dropped, not rounded.
     */
    fun setIssueDatetimeRfc3339(value: String): Result<Unit> {
        val valueSliceMemory = PrimitiveArrayTools.borrowUtf8(value)

        val returnVal = lib.fatoora_InvoiceBuilder_set_issue_datetime_rfc3339(handle, valueSliceMemory.slice);
        try {
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                return Unit.ok()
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

    fun setCurrency(value: String): Result<Unit> {
        val valueSliceMemory = PrimitiveArrayTools.borrowUtf8(value)

        val returnVal = lib.fatoora_InvoiceBuilder_set_currency(handle, valueSliceMemory.slice);
        try {
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                return Unit.ok()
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

    /**
     * Sets the hash of the invoice issued before this one, in Base64. It is not a checksum
     * of the previous XML file, and the builder does not check it.
     */
    fun setPreviousInvoiceHash(value: String): Result<Unit> {
        val valueSliceMemory = PrimitiveArrayTools.borrowUtf8(value)

        val returnVal = lib.fatoora_InvoiceBuilder_set_previous_invoice_hash(handle, valueSliceMemory.slice);
        try {
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                return Unit.ok()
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

    fun setInvoiceCounter(value: ULong): Result<Unit> {

        val returnVal = lib.fatoora_InvoiceBuilder_set_invoice_counter(handle, FFIUint64(value));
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
     * Set the invoice counter and the previous invoice hash together.
     *
     * Building fails if either was also set on its own to another value.
     */
    fun setChainPosition(value: ChainPosition): Result<Unit> {

        val returnVal = lib.fatoora_InvoiceBuilder_set_chain_position(handle, value.handle);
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
     * Does nothing: every line has its own VAT category.
     */
    fun setVatCategory(value: VatCategory): Result<Unit> {

        val returnVal = lib.fatoora_InvoiceBuilder_set_vat_category(handle, value.toNative());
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

    fun setFlags(value: UByte): Result<Unit> {

        val returnVal = lib.fatoora_InvoiceBuilder_set_flags(handle, FFIUint8(value));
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

    fun setSeller(name: String, address: Address, vatId: String, otherId: String?, scheme: String?): Result<Unit> {
        val nameSliceMemory = PrimitiveArrayTools.borrowUtf8(name)
        val vatIdSliceMemory = PrimitiveArrayTools.borrowUtf8(vatId)
        val otherIdSliceMemory = otherId?.let { PrimitiveArrayTools.borrowUtf8(it) }
        val schemeSliceMemory = scheme?.let { PrimitiveArrayTools.borrowUtf8(it) }

        val returnVal = lib.fatoora_InvoiceBuilder_set_seller(handle, nameSliceMemory.slice, address.handle, vatIdSliceMemory.slice, otherIdSliceMemory?.let { OptionSlice.some(it.slice) } ?: OptionSlice.none(), schemeSliceMemory?.let { OptionSlice.some(it.slice) } ?: OptionSlice.none());
        try {
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                return Unit.ok()
            } else {
                val selfEdges: List<Any> = listOf()
                val handle = returnVal.getNativeErr()!!
                val returnOpaque = BindingError(handle, selfEdges, true)
                return returnOpaque.err()
            }
        } finally {
            nameSliceMemory.close()
            vatIdSliceMemory.close()
            otherIdSliceMemory?.close()
            schemeSliceMemory?.close()
        }
    }

    fun setBuyer(name: String, address: Address, vatId: String?, otherId: String?, scheme: String?): Result<Unit> {
        val nameSliceMemory = PrimitiveArrayTools.borrowUtf8(name)
        val vatIdSliceMemory = vatId?.let { PrimitiveArrayTools.borrowUtf8(it) }
        val otherIdSliceMemory = otherId?.let { PrimitiveArrayTools.borrowUtf8(it) }
        val schemeSliceMemory = scheme?.let { PrimitiveArrayTools.borrowUtf8(it) }

        val returnVal = lib.fatoora_InvoiceBuilder_set_buyer(handle, nameSliceMemory.slice, address.handle, vatIdSliceMemory?.let { OptionSlice.some(it.slice) } ?: OptionSlice.none(), otherIdSliceMemory?.let { OptionSlice.some(it.slice) } ?: OptionSlice.none(), schemeSliceMemory?.let { OptionSlice.some(it.slice) } ?: OptionSlice.none());
        try {
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                return Unit.ok()
            } else {
                val selfEdges: List<Any> = listOf()
                val handle = returnVal.getNativeErr()!!
                val returnOpaque = BindingError(handle, selfEdges, true)
                return returnOpaque.err()
            }
        } finally {
            nameSliceMemory.close()
            vatIdSliceMemory?.close()
            otherIdSliceMemory?.close()
            schemeSliceMemory?.close()
        }
    }

    fun addLineItem(description: String, quantity: String, unitCode: String, unitPrice: String, vatRate: String, category: VatCategory): Result<Unit> {
        val descriptionSliceMemory = PrimitiveArrayTools.borrowUtf8(description)
        val quantitySliceMemory = PrimitiveArrayTools.borrowUtf8(quantity)
        val unitCodeSliceMemory = PrimitiveArrayTools.borrowUtf8(unitCode)
        val unitPriceSliceMemory = PrimitiveArrayTools.borrowUtf8(unitPrice)
        val vatRateSliceMemory = PrimitiveArrayTools.borrowUtf8(vatRate)

        val returnVal = lib.fatoora_InvoiceBuilder_add_line_item(handle, descriptionSliceMemory.slice, quantitySliceMemory.slice, unitCodeSliceMemory.slice, unitPriceSliceMemory.slice, vatRateSliceMemory.slice, category.toNative());
        try {
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                return Unit.ok()
            } else {
                val selfEdges: List<Any> = listOf()
                val handle = returnVal.getNativeErr()!!
                val returnOpaque = BindingError(handle, selfEdges, true)
                return returnOpaque.err()
            }
        } finally {
            descriptionSliceMemory.close()
            quantitySliceMemory.close()
            unitCodeSliceMemory.close()
            unitPriceSliceMemory.close()
            vatRateSliceMemory.close()
        }
    }

    fun build(): Result<FinalizedInvoice> {

        val returnVal = lib.fatoora_InvoiceBuilder_build(handle);
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {
            val selfEdges: List<Any> = listOf()
            val handle = nativeOkVal
            val returnOpaque = FinalizedInvoice(handle, selfEdges, true)
            return returnOpaque.ok()
        } else {
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

}
