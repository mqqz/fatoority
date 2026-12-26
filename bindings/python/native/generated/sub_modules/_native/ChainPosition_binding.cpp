#include "diplomat_nanobind_common.hpp"


#include "ChainPosition.hpp"
#include "FinalizedInvoice.hpp"
#include "SignedInvoice.hpp"

namespace _native {
void add_ChainPosition_binding(nb::module_ mod) {
    PyType_Slot _native_ChainPosition_slots[] = {
        {Py_tp_free, (void *)_native::ChainPosition::operator delete },
        {Py_tp_dealloc, (void *)diplomat_tp_dealloc},
        {0, nullptr}};
    
    nb::class_<_native::ChainPosition> opaque(mod, "ChainPosition", nb::type_slots(_native_ChainPosition_slots), "The invoice counter and previous invoice hash that an invoice must have.\n\nEach device numbers its invoices from 1 and puts the hash of the invoice before\ninto every new one. All its documents share this chain, credit and debit notes\ntoo, and a rejected document keeps its place.\n\nNothing is stored here: save the counter and hash of each invoice you issue,\nand lock them while you issue the next one.");
    opaque
        .def_static("after", std::move(maybe_op_unwrap(&_native::ChainPosition::after)), "previous_counter"_a, "previous_hash"_a, "The position after the invoice with this counter and hash.\n\nPass the last invoice the device issued, even if it was rejected. Fails if\nthe counter is zero or has no successor, or if the hash is not the Base64 of\na 32-byte SHA-256 digest.")
        .def_static("after_invoice", std::move(maybe_op_unwrap(&_native::ChainPosition::after_invoice)), "previous"_a, "The position after a signed invoice.\n\nFails if its counter is zero or has no successor.")
        .def("check_finalized", std::move(maybe_op_unwrap(&_native::ChainPosition::check_finalized)), "invoice"_a, "Check that an unsigned invoice has this counter and this previous hash.\n\nFails with an issue for each value that differs. Nothing else is checked.")
        .def("check_signed", std::move(maybe_op_unwrap(&_native::ChainPosition::check_signed)), "invoice"_a, "Check that a signed invoice has this counter and this previous hash.\n\nFails with an issue for each value that differs. Nothing else is checked.")
        .def_static("first", std::move(maybe_op_unwrap(&_native::ChainPosition::first)), "The position of a device's first invoice: counter 1 and the fixed initial hash.")
        .def("invoice_counter", &_native::ChainPosition::invoice_counter, "The invoice counter value (ICV) of the invoice at this position.")
        .def("previous_invoice_hash", std::move(maybe_op_unwrap(&_native::ChainPosition::previous_invoice_hash)), "The previous invoice hash (PIH) of the invoice at this position.");
}

} 