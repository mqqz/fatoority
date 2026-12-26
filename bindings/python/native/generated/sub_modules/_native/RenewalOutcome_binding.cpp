#include "diplomat_nanobind_common.hpp"


#include "Environment.hpp"
#include "RenewalOutcome.hpp"

namespace _native {
void add_RenewalOutcome_binding(nb::module_ mod) {
    PyType_Slot _native_RenewalOutcome_slots[] = {
        {Py_tp_free, (void *)_native::RenewalOutcome::operator delete },
        {Py_tp_dealloc, (void *)diplomat_tp_dealloc},
        {0, nullptr}};
    
    nb::class_<_native::RenewalOutcome> opaque(mod, "RenewalOutcome", nb::type_slots(_native_RenewalOutcome_slots), "What ZATCA returned for a renewal. Exactly one of the two credentials is\npresent: compliance credentials that must pass the compliance checks first, or\nthe new production credentials. Keep the current production credentials until\nyou have the new ones.");
    opaque
        .def("compliance_csid", std::move(maybe_op_unwrap(&_native::RenewalOutcome::compliance_csid)), "The credentials for the compliance checks, to exchange for production\ncredentials afterwards. Absent when the renewal is complete.")
        .def_static("decode_response", std::move(maybe_op_unwrap(&_native::RenewalOutcome::decode_response)), "environment"_a, "status"_a, "body"_a, "Decode the response to a renewal from its HTTP status and body, for example\none stored before a restart. `environment` is the one the request went to:\nthe response does not say it. The body has the token and secret, so protect\nit like the credentials.")
        .def("production_csid", std::move(maybe_op_unwrap(&_native::RenewalOutcome::production_csid)), "The new production credentials. Absent while compliance checks are required.");
}

} 