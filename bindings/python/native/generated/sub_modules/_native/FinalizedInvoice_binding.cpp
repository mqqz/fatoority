#include "diplomat_nanobind_common.hpp"


#include "Certificate.hpp"
#include "ChainPosition.hpp"
#include "FinalizedInvoice.hpp"

namespace _native {
void add_FinalizedInvoice_binding(nb::module_ mod) {
    PyType_Slot _native_FinalizedInvoice_slots[] = {
        {Py_tp_free, (void *)_native::FinalizedInvoice::operator delete },
        {Py_tp_dealloc, (void *)diplomat_tp_dealloc},
        {0, nullptr}};
    
    nb::class_<_native::FinalizedInvoice> opaque(mod, "FinalizedInvoice", nb::type_slots(_native_FinalizedInvoice_slots));
    opaque
        .def("begin_signing", std::move(maybe_op_unwrap(&_native::FinalizedInvoice::begin_signing)), "certificate"_a, "Prepare the invoice for an external signer (HSM, KMS, ...). The invoice stays usable.")
        .def("begin_signing_at", std::move(maybe_op_unwrap(&_native::FinalizedInvoice::begin_signing_at)), "certificate"_a, "signing_time"_a, "`begin_signing` at a time that you give (RFC 3339) instead of the time of the system\nclock. The certificate must be valid at that time, and it is the signing time in\nthe invoice. For an application that decides with another clock, such as its\ndatabase, and for tests. JavaScript's `begin_signing` passes the time of the host,\nbecause WASM has no clock.")
        .def("compute_invoice_hash", std::move(maybe_op_unwrap(&_native::FinalizedInvoice::compute_invoice_hash)), "The Base64 invoice hash of this invoice's XML, calculated on each call. Signing does\nnot change it. For an invoice read from XML, this is the hash of the XML written\nagain, which can differ from the hash of the source text.")
        .def("data", std::move(maybe_op_unwrap(&_native::FinalizedInvoice::data)))
        .def("ensure_chain_position", std::move(maybe_op_unwrap(&_native::FinalizedInvoice::ensure_chain_position)), "position"_a, "Fail unless the invoice has the position's counter and previous hash.\n\nThe error has an issue for each value that differs. Nothing else is checked.")
        .def_static("from_file", std::move(maybe_op_unwrap(&_native::FinalizedInvoice::from_file)), "value"_a)
        .def_static("from_xml", std::move(maybe_op_unwrap(&_native::FinalizedInvoice::from_xml)), "value"_a)
        .def("hash", std::move(maybe_op_unwrap(&_native::FinalizedInvoice::hash)), "Deprecated: the former name of `compute_invoice_hash`.")
        .def("totals", std::move(maybe_op_unwrap(&_native::FinalizedInvoice::totals)))
        .def("xml", std::move(maybe_op_unwrap(&_native::FinalizedInvoice::xml)));
}

} 