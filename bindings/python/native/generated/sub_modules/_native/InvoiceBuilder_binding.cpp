#include "diplomat_nanobind_common.hpp"


#include "Address.hpp"
#include "Adjustment.hpp"
#include "AllowanceCharge.hpp"
#include "ChainPosition.hpp"
#include "InvoiceBuilder.hpp"
#include "InvoiceLineItem.hpp"
#include "InvoiceSubType.hpp"
#include "InvoiceTypeKind.hpp"
#include "OriginalInvoiceRef.hpp"
#include "PaymentMeans.hpp"
#include "TaxExemption.hpp"
#include "VatBreakdown.hpp"
#include "VatCategory.hpp"

namespace _native {
void add_InvoiceBuilder_binding(nb::module_ mod) {
    PyType_Slot _native_InvoiceBuilder_slots[] = {
        {Py_tp_free, (void *)_native::InvoiceBuilder::operator delete },
        {Py_tp_dealloc, (void *)diplomat_tp_dealloc},
        {0, nullptr}};
    
    nb::class_<_native::InvoiceBuilder> opaque(mod, "InvoiceBuilder", nb::type_slots(_native_InvoiceBuilder_slots));
    opaque
        .def("add_adjustment", std::move(maybe_op_unwrap(&_native::InvoiceBuilder::add_adjustment)), "adjustment"_a)
        .def("add_allowance", std::move(maybe_op_unwrap(&_native::InvoiceBuilder::add_allowance)), "value"_a, "category"_a, "rate"_a, "exemption"_a, "Append a document-level allowance (discount), mirroring core `InvoiceBuilder::allowance`.")
        .def("add_billing_reference", std::move(maybe_op_unwrap(&_native::InvoiceBuilder::add_billing_reference)), "value"_a)
        .def("add_buyer_identifier", std::move(maybe_op_unwrap(&_native::InvoiceBuilder::add_buyer_identifier)), "value"_a, "scheme"_a= nb::none(), "Add another identifier to the buyer that is set.\n\nIt belongs to that buyer: setting the buyer again replaces it too.\nFails if no buyer is set yet.")
        .def("add_charge", std::move(maybe_op_unwrap(&_native::InvoiceBuilder::add_charge)), "value"_a, "category"_a, "rate"_a, "exemption"_a, "Append a document-level charge, mirroring core `InvoiceBuilder::charge`.")
        .def("add_item", std::move(maybe_op_unwrap(&_native::InvoiceBuilder::add_item)), "item"_a)
        .def("add_line_item", std::move(maybe_op_unwrap(&_native::InvoiceBuilder::add_line_item)), "description"_a, "quantity"_a, "unit_code"_a, "unit_price"_a, "vat_rate"_a, "category"_a)
        .def("add_note", std::move(maybe_op_unwrap(&_native::InvoiceBuilder::add_note)), "language"_a= nb::none(), "value"_a)
        .def("add_payment_means", std::move(maybe_op_unwrap(&_native::InvoiceBuilder::add_payment_means)), "value"_a)
        .def("add_seller_identifier", std::move(maybe_op_unwrap(&_native::InvoiceBuilder::add_seller_identifier)), "value"_a, "scheme"_a= nb::none(), "Add another identifier to the seller that is set.\n\nIt belongs to that seller: setting the seller again replaces it too.\nFails if no seller is set yet.")
        .def("add_tax_exemption", std::move(maybe_op_unwrap(&_native::InvoiceBuilder::add_tax_exemption)), "category"_a, "rate"_a, "exemption"_a)
        .def("add_vat_breakdown", std::move(maybe_op_unwrap(&_native::InvoiceBuilder::add_vat_breakdown)), "value"_a)
        .def("build", std::move(maybe_op_unwrap(&_native::InvoiceBuilder::build)))
        .def_static("new", std::move(maybe_op_unwrap(&_native::InvoiceBuilder::new_)), "kind"_a, "subtype"_a, "original_id"_a= nb::none(), "original_uuid"_a= nb::none(), "original_date"_a= nb::none(), "reason"_a= nb::none())
        .def_static("new_with_reference", std::move(maybe_op_unwrap(&_native::InvoiceBuilder::new_with_reference)), "kind"_a, "subtype"_a, "reference"_a, "reason"_a, "Construct a credit or debit note with a complete billing reference.")
        .def("set_buyer", std::move(maybe_op_unwrap(&_native::InvoiceBuilder::set_buyer)), "name"_a, "address"_a, "vat_id"_a= nb::none(), "other_id"_a= nb::none(), "scheme"_a= nb::none())
        .def("set_buyer_without_address", std::move(maybe_op_unwrap(&_native::InvoiceBuilder::set_buyer_without_address)), "name"_a, "vat_id"_a= nb::none(), "other_id"_a= nb::none(), "scheme"_a= nb::none())
        .def("set_chain_position", std::move(maybe_op_unwrap(&_native::InvoiceBuilder::set_chain_position)), "value"_a, "Set the invoice counter and the previous invoice hash together.\n\nBuilding fails if either was also set on its own to another value.")
        .def("set_contract_id", std::move(maybe_op_unwrap(&_native::InvoiceBuilder::set_contract_id)), "value"_a)
        .def("set_currency", std::move(maybe_op_unwrap(&_native::InvoiceBuilder::set_currency)), "value"_a)
        .def("set_delivery", std::move(maybe_op_unwrap(&_native::InvoiceBuilder::set_delivery)), "actual"_a= nb::none(), "latest"_a= nb::none())
        .def("set_flags", std::move(maybe_op_unwrap(&_native::InvoiceBuilder::set_flags)), "value"_a)
        .def("set_id", std::move(maybe_op_unwrap(&_native::InvoiceBuilder::set_id)), "value"_a)
        .def("set_invoice_counter", std::move(maybe_op_unwrap(&_native::InvoiceBuilder::set_invoice_counter)), "value"_a)
        .def("set_issue_datetime", std::move(maybe_op_unwrap(&_native::InvoiceBuilder::set_issue_datetime)), "value"_a, "Sets the issue time: `YYYY-MM-DDTHH:MM:SS` in Riyadh time, or with a final `Z` in\nUTC. The invoice states the same clock. Between 00:00 and 03:00 in Riyadh, the UTC\ndate is the day before, which can be in another tax period. Riyadh time can also end\nwith `+03:00`; another offset is an error.")
        .def("set_payable_rounding_amount", std::move(maybe_op_unwrap(&_native::InvoiceBuilder::set_payable_rounding_amount)), "amount"_a)
        .def("set_payment_instruction", std::move(maybe_op_unwrap(&_native::InvoiceBuilder::set_payment_instruction)), "instruction"_a, "Sets the reason for a credit or debit note: the first note of every payment means,\nas ZATCA wants a note on each one (BR-KSA-17). In other invoices it only goes on the\nfirst payment means. The payment means can be added before or after this call, and\ntheir own notes follow. If a payment means already starts with the same text, it is\nnot repeated there. Replaces the note of an earlier call and the reason given to the\nconstructor, but no note of a payment means.")
        .def("set_prepaid_amount", std::move(maybe_op_unwrap(&_native::InvoiceBuilder::set_prepaid_amount)), "amount"_a, "Sets the prepaid amount, which reduces the amount to pay. Not needed with prepayment\nlines: building adds up what they state. An amount that is set, also zero, must be\nequal to that sum.")
        .def("set_previous_invoice_hash", std::move(maybe_op_unwrap(&_native::InvoiceBuilder::set_previous_invoice_hash)), "value"_a, "Sets the hash of the invoice issued before this one, in Base64. It is not a checksum\nof the previous XML file, and the builder does not check it.")
        .def("set_purchase_order_id", std::move(maybe_op_unwrap(&_native::InvoiceBuilder::set_purchase_order_id)), "value"_a)
        .def("set_seller", std::move(maybe_op_unwrap(&_native::InvoiceBuilder::set_seller)), "name"_a, "address"_a, "vat_id"_a, "other_id"_a= nb::none(), "scheme"_a= nb::none())
        .def("set_tax_currency", std::move(maybe_op_unwrap(&_native::InvoiceBuilder::set_tax_currency)), "currency"_a, "amount"_a)
        .def("set_uuid", std::move(maybe_op_unwrap(&_native::InvoiceBuilder::set_uuid)), "value"_a)
        .def("set_vat_category", std::move(maybe_op_unwrap(&_native::InvoiceBuilder::set_vat_category)), "value"_a, "Does nothing: every line has its own VAT category.");
}

} 