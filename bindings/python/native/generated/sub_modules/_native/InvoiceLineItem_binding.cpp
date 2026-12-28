#include "diplomat_nanobind_common.hpp"


#include "InvoiceLineItem.hpp"
#include "OriginalInvoiceRef.hpp"
#include "TaxExemption.hpp"
#include "VatBreakdown.hpp"
#include "VatCategory.hpp"

namespace _native {
void add_InvoiceLineItem_binding(nb::module_ mod) {
    PyType_Slot _native_InvoiceLineItem_slots[] = {
        {Py_tp_free, (void *)_native::InvoiceLineItem::operator delete },
        {Py_tp_dealloc, (void *)diplomat_tp_dealloc},
        {0, nullptr}};
    
    nb::class_<_native::InvoiceLineItem> opaque(mod, "InvoiceLineItem", nb::type_slots(_native_InvoiceLineItem_slots));
    opaque
        .def("adjustment", std::move(maybe_op_unwrap(&_native::InvoiceLineItem::adjustment)), "index"_a)
        .def("adjustment_kind", std::move(maybe_op_unwrap(&_native::InvoiceLineItem::adjustment_kind)), "index"_a)
        .def("adjustments_len", &_native::InvoiceLineItem::adjustments_len)
        .def("description", std::move(maybe_op_unwrap(&_native::InvoiceLineItem::description)))
        .def("document_reference", std::move(maybe_op_unwrap(&_native::InvoiceLineItem::document_reference)), "index"_a)
        .def("document_references_len", &_native::InvoiceLineItem::document_references_len)
        .def("exemption", std::move(maybe_op_unwrap(&_native::InvoiceLineItem::exemption)))
        .def("gross_amount", &_native::InvoiceLineItem::gross_amount, "The line amount with VAT (KSA-12, `cbc:RoundingAmount`), as the XML states it: the\ntotal amount plus the VAT amount. Absent if the line leaves it out of the XML.")
        .def("has_gross_amount", &_native::InvoiceLineItem::has_gross_amount)
        .def("has_tax_total", &_native::InvoiceLineItem::has_tax_total)
        .def("has_vat_rate", &_native::InvoiceLineItem::has_vat_rate)
        .def("id", &_native::InvoiceLineItem::id)
        .def("item_buyer_identifier", std::move(maybe_op_unwrap(&_native::InvoiceLineItem::item_buyer_identifier)))
        .def("item_gross_price", &_native::InvoiceLineItem::item_gross_price)
        .def("item_price_base_quantity", &_native::InvoiceLineItem::item_price_base_quantity)
        .def("item_price_base_quantity_unit_code", &_native::InvoiceLineItem::item_price_base_quantity_unit_code)
        .def("item_price_discount", &_native::InvoiceLineItem::item_price_discount)
        .def("item_seller_identifier", std::move(maybe_op_unwrap(&_native::InvoiceLineItem::item_seller_identifier)))
        .def("item_standard_identifier", std::move(maybe_op_unwrap(&_native::InvoiceLineItem::item_standard_identifier)))
        .def_static("new", std::move(maybe_op_unwrap(&_native::InvoiceLineItem::new_)), "description"_a, "quantity"_a, "unit_code"_a, "unit_price"_a, "rate"_a, "category"_a)
        .def_static("prepayment", std::move(maybe_op_unwrap(&_native::InvoiceLineItem::prepayment)), "description"_a, "reference"_a, "paid"_a, "Creates the line that deducts an invoice for an advance payment. ZATCA requires the ID,\nissue date and issue time of that invoice; its document type code is set to `386`.\n`paid` is the amount before VAT and the VAT that it states; a rate that it omits is\nstated as zero. The line itself is zero, and has the VAT category and rate of `paid`. If\nthe advance invoice has more VAT categories or rates, start with one that this invoice\nalso sells, and add the others as further tax subtotals of the line. Building the\ninvoice adds up the prepaid amount.")
        .def("quantity", std::move(maybe_op_unwrap(&_native::InvoiceLineItem::quantity)))
        .def("tax_subtotal", std::move(maybe_op_unwrap(&_native::InvoiceLineItem::tax_subtotal)), "index"_a)
        .def("tax_subtotals_len", &_native::InvoiceLineItem::tax_subtotals_len)
        .def("total_amount", std::move(maybe_op_unwrap(&_native::InvoiceLineItem::total_amount)))
        .def("unit_code", std::move(maybe_op_unwrap(&_native::InvoiceLineItem::unit_code)))
        .def("unit_price", std::move(maybe_op_unwrap(&_native::InvoiceLineItem::unit_price)))
        .def("vat_amount", std::move(maybe_op_unwrap(&_native::InvoiceLineItem::vat_amount)))
        .def("vat_category", &_native::InvoiceLineItem::vat_category)
        .def("vat_rate", std::move(maybe_op_unwrap(&_native::InvoiceLineItem::vat_rate)))
        .def("with_document_reference", std::move(maybe_op_unwrap(&_native::InvoiceLineItem::with_document_reference)), "reference"_a)
        .def("with_metadata", std::move(maybe_op_unwrap(&_native::InvoiceLineItem::with_metadata)), "id"_a= nb::none(), "exemption"_a)
        .def("with_tax_subtotal", std::move(maybe_op_unwrap(&_native::InvoiceLineItem::with_tax_subtotal)), "subtotal"_a);
}

} 