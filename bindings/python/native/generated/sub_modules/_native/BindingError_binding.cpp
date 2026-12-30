#include "diplomat_nanobind_common.hpp"


#include "BindingError.hpp"

namespace _native {
void add_BindingError_binding(nb::module_ mod) {
    PyType_Slot _native_BindingError_slots[] = {
        {Py_tp_free, (void *)_native::BindingError::operator delete },
        {Py_tp_dealloc, (void *)diplomat_tp_dealloc},
        {0, nullptr}};
    
    nb::class_<_native::BindingError> opaque(mod, "BindingError", nb::type_slots(_native_BindingError_slots));
    opaque
        .def("code", &_native::BindingError::code)
        .def("details_json", &_native::BindingError::details_json)
        .def("issuance_finding", std::move(maybe_op_unwrap(&_native::BindingError::issuance_finding)), "index"_a, "The finding at `index`: those of the profile report, then those of the checks that\nit does not cover. Null if there is none.")
        .def("issuance_findings_len", &_native::BindingError::issuance_findings_len, "How many findings a failed check before issuance has, warnings too; 0 for every\nother error.")
        .def("issuance_report", std::move(maybe_op_unwrap(&_native::BindingError::issuance_report)), "The report of a failed check before issuance, with its outcome and every finding, or\nnull for every other error.")
        .def("message", &_native::BindingError::message);
}

} 