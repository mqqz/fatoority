#include "diplomat_nanobind_common.hpp"


#include "PendingCsrSignature.hpp"

namespace _native {
void add_PendingCsrSignature_binding(nb::module_ mod) {
    PyType_Slot _native_PendingCsrSignature_slots[] = {
        {Py_tp_free, (void *)_native::PendingCsrSignature::operator delete },
        {Py_tp_dealloc, (void *)diplomat_tp_dealloc},
        {0, nullptr}};
    
    nb::class_<_native::PendingCsrSignature> opaque(mod, "PendingCsrSignature", nb::type_slots(_native_PendingCsrSignature_slots), "A CSR prepared for an external signer. Sign `prehash` as-is, then finish.");
    opaque
        .def("finish_der", std::move(maybe_op_unwrap(&_native::PendingCsrSignature::finish_der)), "signature"_a, "Finish with a DER ECDSA signature. Consumes the pending signature, even on failure.")
        .def("finish_raw", std::move(maybe_op_unwrap(&_native::PendingCsrSignature::finish_raw)), "signature"_a, "Finish with a raw 64-byte `r ‖ s` signature. Consumes the pending signature, even on failure.")
        .def("prehash_bytes", std::move(maybe_op_unwrap(&_native::PendingCsrSignature::prehash_bytes)));
}

} 