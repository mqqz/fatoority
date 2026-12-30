#include "diplomat_nanobind_common.hpp"


#include "LocallyValidatedInvoice.hpp"

namespace _native {
void add_LocallyValidatedInvoice_binding(nb::module_ mod) {
    PyType_Slot _native_LocallyValidatedInvoice_slots[] = {
        {Py_tp_free, (void *)_native::LocallyValidatedInvoice::operator delete },
        {Py_tp_dealloc, (void *)diplomat_tp_dealloc},
        {0, nullptr}};
    
    nb::class_<_native::LocallyValidatedInvoice> opaque(mod, "LocallyValidatedInvoice", nb::type_slots(_native_LocallyValidatedInvoice_slots), "A signed invoice that passed the local checks before issuance, with its evidence.\n\nOnly that validation creates one; it cannot be built from a report. It does not mean\nthat ZATCA accepted or cleared the invoice, that the certificate is trusted or not\nrevoked, or that no other invoice took the same chain position.");
    opaque
        .def("invoice", std::move(maybe_op_unwrap(&_native::LocallyValidatedInvoice::invoice)), "The invoice that was checked, with exactly the same XML.")
        .def("report", std::move(maybe_op_unwrap(&_native::LocallyValidatedInvoice::report)), "The whole evidence, to store. Its outcome is always `Passed`.")
        .def("warning", std::move(maybe_op_unwrap(&_native::LocallyValidatedInvoice::warning)), "index"_a, "The warning at `index`: those of the profile report, then those about the certificate.")
        .def("warnings_len", &_native::LocallyValidatedInvoice::warnings_len);
}

} 