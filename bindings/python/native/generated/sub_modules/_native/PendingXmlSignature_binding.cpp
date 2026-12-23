#include "diplomat_nanobind_common.hpp"


#include "PendingXmlSignature.hpp"

namespace _native {
void add_PendingXmlSignature_binding(nb::module_ mod) {
    PyType_Slot _native_PendingXmlSignature_slots[] = {
        {Py_tp_free, (void *)_native::PendingXmlSignature::operator delete },
        {Py_tp_dealloc, (void *)diplomat_tp_dealloc},
        {0, nullptr}};
    
    nb::class_<_native::PendingXmlSignature> opaque(mod, "PendingXmlSignature", nb::type_slots(_native_PendingXmlSignature_slots), "Invoice XML prepared for an external signer. Sign `prehash` as-is, then finish.");
    opaque
        .def("finish_der", std::move(maybe_op_unwrap(&_native::PendingXmlSignature::finish_der)), "signature"_a, "Finish with a DER ECDSA signature and return the signed XML. Consumes the pending signature.")
        .def("finish_raw", std::move(maybe_op_unwrap(&_native::PendingXmlSignature::finish_raw)), "signature"_a, "Finish with a raw 64-byte `r ‖ s` signature and return the signed XML. Consumes the pending signature.")
        .def("prehash_bytes", std::move(maybe_op_unwrap(&_native::PendingXmlSignature::prehash_bytes)));
}

} 