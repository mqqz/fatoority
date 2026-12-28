package com.fatoora.raw;
import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface InvoiceLineItemLib: Library {
    fun fatoora_InvoiceLineItem_destroy(handle: Pointer)
    fun fatoora_InvoiceLineItem_to_json(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_InvoiceLineItem_from_json(json: Slice): ResultPointerPointer
    fun fatoora_InvoiceLineItem_item_gross_price(handle: Pointer, write: Pointer): OptionUnit
    fun fatoora_InvoiceLineItem_item_price_discount(handle: Pointer, write: Pointer): OptionUnit
    fun fatoora_InvoiceLineItem_item_price_base_quantity(handle: Pointer, write: Pointer): OptionUnit
    fun fatoora_InvoiceLineItem_item_price_base_quantity_unit_code(handle: Pointer, write: Pointer): OptionUnit
    fun fatoora_InvoiceLineItem_adjustments_len(handle: Pointer): FFISizet
    fun fatoora_InvoiceLineItem_adjustment(handle: Pointer, index: FFISizet): ResultPointerPointer
    fun fatoora_InvoiceLineItem_adjustment_kind(handle: Pointer, index: FFISizet): ResultIntPointer
    fun fatoora_InvoiceLineItem_item_seller_identifier(handle: Pointer): ResultPointerPointer
    fun fatoora_InvoiceLineItem_item_buyer_identifier(handle: Pointer): ResultPointerPointer
    fun fatoora_InvoiceLineItem_item_standard_identifier(handle: Pointer): ResultPointerPointer
    fun fatoora_InvoiceLineItem_prepayment(description: Slice, reference: Pointer, paid: Pointer): ResultPointerPointer
    fun fatoora_InvoiceLineItem_with_document_reference(handle: Pointer, reference: Pointer): ResultPointerPointer
    fun fatoora_InvoiceLineItem_with_tax_subtotal(handle: Pointer, subtotal: Pointer): ResultPointerPointer
    fun fatoora_InvoiceLineItem_document_references_len(handle: Pointer): FFISizet
    fun fatoora_InvoiceLineItem_document_reference(handle: Pointer, index: FFISizet): ResultPointerPointer
    fun fatoora_InvoiceLineItem_tax_subtotals_len(handle: Pointer): FFISizet
    fun fatoora_InvoiceLineItem_tax_subtotal(handle: Pointer, index: FFISizet): ResultPointerPointer
    fun fatoora_InvoiceLineItem_new(description: Slice, quantity: Slice, unitCode: Slice, unitPrice: Slice, rate: Slice, category: Int): ResultPointerPointer
    fun fatoora_InvoiceLineItem_with_metadata(handle: Pointer, id: OptionSlice, exemption: Pointer): ResultPointerPointer
    fun fatoora_InvoiceLineItem_id(handle: Pointer, write: Pointer): OptionUnit
    fun fatoora_InvoiceLineItem_exemption(handle: Pointer): ResultPointerPointer
    fun fatoora_InvoiceLineItem_description(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_InvoiceLineItem_unit_code(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_InvoiceLineItem_quantity(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_InvoiceLineItem_unit_price(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_InvoiceLineItem_total_amount(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_InvoiceLineItem_vat_rate(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_InvoiceLineItem_vat_amount(handle: Pointer, write: Pointer): ResultUnitPointer
    fun fatoora_InvoiceLineItem_has_vat_rate(handle: Pointer): Byte
    fun fatoora_InvoiceLineItem_has_tax_total(handle: Pointer): Byte
    fun fatoora_InvoiceLineItem_has_gross_amount(handle: Pointer): Byte
    fun fatoora_InvoiceLineItem_gross_amount(handle: Pointer, write: Pointer): OptionUnit
    fun fatoora_InvoiceLineItem_vat_category(handle: Pointer): Int
}

class InvoiceLineItem internal constructor (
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
            lib.fatoora_InvoiceLineItem_destroy(handle)
    }

    companion object {
        internal val libClass: Class<InvoiceLineItemLib> = InvoiceLineItemLib::class.java
        internal val lib: InvoiceLineItemLib = Native.load("fatoora_ffi", libClass)
        @JvmStatic

        /**
         * Restore a value from its own `to_json`. Not for other JSON: nothing is checked.
         */
        fun fromJson(json: String): Result<InvoiceLineItem> {
            val jsonSliceMemory = PrimitiveArrayTools.borrowUtf8(json)

            val returnVal = lib.fatoora_InvoiceLineItem_from_json(jsonSliceMemory.slice);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal
                    val returnOpaque = InvoiceLineItem(handle, selfEdges, true)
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

        /**
         * Creates the line that deducts an invoice for an advance payment. ZATCA requires the ID,
         * issue date and issue time of that invoice; its document type code is set to `386`.
         * `paid` is the amount before VAT and the VAT that it states; a rate that it omits is
         * stated as zero. The line itself is zero, and has the VAT category and rate of `paid`. If
         * the advance invoice has more VAT categories or rates, start with one that this invoice
         * also sells, and add the others as further tax subtotals of the line. Building the
         * invoice adds up the prepaid amount.
         */
        fun prepayment(description: String, reference: OriginalInvoiceRef, paid: VatBreakdown): Result<InvoiceLineItem> {
            val descriptionSliceMemory = PrimitiveArrayTools.borrowUtf8(description)

            val returnVal = lib.fatoora_InvoiceLineItem_prepayment(descriptionSliceMemory.slice, reference.handle, paid.handle);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal
                    val returnOpaque = InvoiceLineItem(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    val selfEdges: List<Any> = listOf()
                    val handle = returnVal.getNativeErr()!!
                    val returnOpaque = BindingError(handle, selfEdges, true)
                    return returnOpaque.err()
                }
            } finally {
                descriptionSliceMemory.close()
            }
        }
        @JvmStatic

        fun new_(description: String, quantity: String, unitCode: String, unitPrice: String, rate: String, category: VatCategory): Result<InvoiceLineItem> {
            val descriptionSliceMemory = PrimitiveArrayTools.borrowUtf8(description)
            val quantitySliceMemory = PrimitiveArrayTools.borrowUtf8(quantity)
            val unitCodeSliceMemory = PrimitiveArrayTools.borrowUtf8(unitCode)
            val unitPriceSliceMemory = PrimitiveArrayTools.borrowUtf8(unitPrice)
            val rateSliceMemory = PrimitiveArrayTools.borrowUtf8(rate)

            val returnVal = lib.fatoora_InvoiceLineItem_new(descriptionSliceMemory.slice, quantitySliceMemory.slice, unitCodeSliceMemory.slice, unitPriceSliceMemory.slice, rateSliceMemory.slice, category.toNative());
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal
                    val returnOpaque = InvoiceLineItem(handle, selfEdges, true)
                    return returnOpaque.ok()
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
                rateSliceMemory.close()
            }
        }
    }

    /**
     * The exact value as JSON, for a binding that keeps no native object.
     */
    fun toJson(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_InvoiceLineItem_to_json(handle, write);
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

    fun itemGrossPrice(): String? {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_InvoiceLineItem_item_gross_price(handle, write);

        if (returnVal.option() == null) {
            DW.lib.diplomat_buffer_write_destroy(write)
            return null
        }

        val returnString = DW.writeToString(write)
        return returnString

    }

    fun itemPriceDiscount(): String? {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_InvoiceLineItem_item_price_discount(handle, write);

        if (returnVal.option() == null) {
            DW.lib.diplomat_buffer_write_destroy(write)
            return null
        }

        val returnString = DW.writeToString(write)
        return returnString

    }

    fun itemPriceBaseQuantity(): String? {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_InvoiceLineItem_item_price_base_quantity(handle, write);

        if (returnVal.option() == null) {
            DW.lib.diplomat_buffer_write_destroy(write)
            return null
        }

        val returnString = DW.writeToString(write)
        return returnString

    }

    fun itemPriceBaseQuantityUnitCode(): String? {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_InvoiceLineItem_item_price_base_quantity_unit_code(handle, write);

        if (returnVal.option() == null) {
            DW.lib.diplomat_buffer_write_destroy(write)
            return null
        }

        val returnString = DW.writeToString(write)
        return returnString

    }

    fun adjustmentsLen(): ULong {

        val returnVal = lib.fatoora_InvoiceLineItem_adjustments_len(handle);
        return (returnVal.toULong())
    }

    fun adjustment(index: ULong): Result<Adjustment> {

        val returnVal = lib.fatoora_InvoiceLineItem_adjustment(handle, FFISizet(index));
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {
            val selfEdges: List<Any> = listOf()
            val handle = nativeOkVal
            val returnOpaque = Adjustment(handle, selfEdges, true)
            return returnOpaque.ok()
        } else {
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

    fun adjustmentKind(index: ULong): Result<AdjustmentKind> {

        val returnVal = lib.fatoora_InvoiceLineItem_adjustment_kind(handle, FFISizet(index));
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {
            return (AdjustmentKind.fromNative(nativeOkVal)).ok()
        } else {
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

    fun itemSellerIdentifier(): Result<OtherId?> {

        val returnVal = lib.fatoora_InvoiceLineItem_item_seller_identifier(handle);
        val nativeOkVal = returnVal.getNativeOk();
        if (returnVal.isOk == 1.toByte()) {
            val selfEdges: List<Any> = listOf()
            val handle = nativeOkVal ?: return Result.success(null)
            val returnOpaque = OtherId(handle, selfEdges, true)
            return returnOpaque.ok()
        } else {
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

    fun itemBuyerIdentifier(): Result<OtherId?> {

        val returnVal = lib.fatoora_InvoiceLineItem_item_buyer_identifier(handle);
        val nativeOkVal = returnVal.getNativeOk();
        if (returnVal.isOk == 1.toByte()) {
            val selfEdges: List<Any> = listOf()
            val handle = nativeOkVal ?: return Result.success(null)
            val returnOpaque = OtherId(handle, selfEdges, true)
            return returnOpaque.ok()
        } else {
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

    fun itemStandardIdentifier(): Result<OtherId?> {

        val returnVal = lib.fatoora_InvoiceLineItem_item_standard_identifier(handle);
        val nativeOkVal = returnVal.getNativeOk();
        if (returnVal.isOk == 1.toByte()) {
            val selfEdges: List<Any> = listOf()
            val handle = nativeOkVal ?: return Result.success(null)
            val returnOpaque = OtherId(handle, selfEdges, true)
            return returnOpaque.ok()
        } else {
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

    fun withDocumentReference(reference: OriginalInvoiceRef): Result<InvoiceLineItem> {

        val returnVal = lib.fatoora_InvoiceLineItem_with_document_reference(handle, reference.handle);
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {
            val selfEdges: List<Any> = listOf()
            val handle = nativeOkVal
            val returnOpaque = InvoiceLineItem(handle, selfEdges, true)
            return returnOpaque.ok()
        } else {
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

    fun withTaxSubtotal(subtotal: VatBreakdown): Result<InvoiceLineItem> {

        val returnVal = lib.fatoora_InvoiceLineItem_with_tax_subtotal(handle, subtotal.handle);
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {
            val selfEdges: List<Any> = listOf()
            val handle = nativeOkVal
            val returnOpaque = InvoiceLineItem(handle, selfEdges, true)
            return returnOpaque.ok()
        } else {
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

    fun documentReferencesLen(): ULong {

        val returnVal = lib.fatoora_InvoiceLineItem_document_references_len(handle);
        return (returnVal.toULong())
    }

    fun documentReference(index: ULong): Result<OriginalInvoiceRef> {

        val returnVal = lib.fatoora_InvoiceLineItem_document_reference(handle, FFISizet(index));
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
    }

    fun taxSubtotalsLen(): ULong {

        val returnVal = lib.fatoora_InvoiceLineItem_tax_subtotals_len(handle);
        return (returnVal.toULong())
    }

    fun taxSubtotal(index: ULong): Result<VatBreakdown> {

        val returnVal = lib.fatoora_InvoiceLineItem_tax_subtotal(handle, FFISizet(index));
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {
            val selfEdges: List<Any> = listOf()
            val handle = nativeOkVal
            val returnOpaque = VatBreakdown(handle, selfEdges, true)
            return returnOpaque.ok()
        } else {
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

    fun withMetadata(id: String?, exemption: TaxExemption): Result<InvoiceLineItem> {
        val idSliceMemory = id?.let { PrimitiveArrayTools.borrowUtf8(it) }

        val returnVal = lib.fatoora_InvoiceLineItem_with_metadata(handle, idSliceMemory?.let { OptionSlice.some(it.slice) } ?: OptionSlice.none(), exemption.handle);
        try {
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal
                val returnOpaque = InvoiceLineItem(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                val selfEdges: List<Any> = listOf()
                val handle = returnVal.getNativeErr()!!
                val returnOpaque = BindingError(handle, selfEdges, true)
                return returnOpaque.err()
            }
        } finally {
            idSliceMemory?.close()
        }
    }

    fun id(): String? {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_InvoiceLineItem_id(handle, write);

        if (returnVal.option() == null) {
            DW.lib.diplomat_buffer_write_destroy(write)
            return null
        }

        val returnString = DW.writeToString(write)
        return returnString

    }

    fun exemption(): Result<TaxExemption> {

        val returnVal = lib.fatoora_InvoiceLineItem_exemption(handle);
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {
            val selfEdges: List<Any> = listOf()
            val handle = nativeOkVal
            val returnOpaque = TaxExemption(handle, selfEdges, true)
            return returnOpaque.ok()
        } else {
            val selfEdges: List<Any> = listOf()
            val handle = returnVal.getNativeErr()!!
            val returnOpaque = BindingError(handle, selfEdges, true)
            return returnOpaque.err()
        }
    }

    fun description(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_InvoiceLineItem_description(handle, write);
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

    fun unitCode(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_InvoiceLineItem_unit_code(handle, write);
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

    fun quantity(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_InvoiceLineItem_quantity(handle, write);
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

    fun unitPrice(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_InvoiceLineItem_unit_price(handle, write);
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

    fun totalAmount(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_InvoiceLineItem_total_amount(handle, write);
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

    fun vatRate(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_InvoiceLineItem_vat_rate(handle, write);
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

    fun vatAmount(): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_InvoiceLineItem_vat_amount(handle, write);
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

    fun hasVatRate(): Boolean {

        val returnVal = lib.fatoora_InvoiceLineItem_has_vat_rate(handle);
        return (returnVal > 0)
    }

    fun hasTaxTotal(): Boolean {

        val returnVal = lib.fatoora_InvoiceLineItem_has_tax_total(handle);
        return (returnVal > 0)
    }

    fun hasGrossAmount(): Boolean {

        val returnVal = lib.fatoora_InvoiceLineItem_has_gross_amount(handle);
        return (returnVal > 0)
    }

    /**
     * The line amount with VAT (KSA-12, `cbc:RoundingAmount`), as the XML states it: the
     * total amount plus the VAT amount. Absent if the line leaves it out of the XML.
     */
    fun grossAmount(): String? {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.fatoora_InvoiceLineItem_gross_amount(handle, write);

        if (returnVal.option() == null) {
            DW.lib.diplomat_buffer_write_destroy(write)
            return null
        }

        val returnString = DW.writeToString(write)
        return returnString

    }

    fun vatCategory(): VatCategory {

        val returnVal = lib.fatoora_InvoiceLineItem_vat_category(handle);
        return (VatCategory.fromNative(returnVal))
    }

}
