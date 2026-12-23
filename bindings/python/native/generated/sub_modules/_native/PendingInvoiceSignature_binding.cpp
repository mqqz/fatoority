#include "diplomat_nanobind_common.hpp"


#include "PendingInvoiceSignature.hpp"

namespace _native {
void add_PendingInvoiceSignature_binding(nb::module_ mod) {
    PyType_Slot _native_PendingInvoiceSignature_slots[] = {
        {Py_tp_free, (void *)_native::PendingInvoiceSignature::operator delete },
        {Py_tp_dealloc, (void *)diplomat_tp_dealloc},
        {0, nullptr}};
    
    nb::class_<_native::PendingInvoiceSignature> opaque(mod, "PendingInvoiceSignature", nb::type_slots(_native_PendingInvoiceSignature_slots), "An invoice prepared for an external signer. Sign `prehash` as-is, then finish.");
    opaque
        .def("finish_der", std::move(maybe_op_unwrap(&_native::PendingInvoiceSignature::finish_der)), "signature"_a, "Finish with a DER ECDSA signature. Consumes the pending signature, even on failure.")
        .def("finish_raw", std::move(maybe_op_unwrap(&_native::PendingInvoiceSignature::finish_raw)), "signature"_a, "Finish with a raw 64-byte `r ‖ s` signature. Consumes the pending signature, even on failure.")
        .def("prehash_bytes", std::move(maybe_op_unwrap(&_native::PendingInvoiceSignature::prehash_bytes)));
}

} 