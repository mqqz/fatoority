#include "diplomat_nanobind_common.hpp"


#include "Environment.hpp"
#include "ProductionCsid.hpp"

namespace _native {
void add_ProductionCsid_binding(nb::module_ mod) {
    PyType_Slot _native_ProductionCsid_slots[] = {
        {Py_tp_free, (void *)_native::ProductionCsid::operator delete },
        {Py_tp_dealloc, (void *)diplomat_tp_dealloc},
        {0, nullptr}};
    
    nb::class_<_native::ProductionCsid> opaque(mod, "ProductionCsid", nb::type_slots(_native_ProductionCsid_slots));
    opaque
        .def("binary_security_token", std::move(maybe_op_unwrap(&_native::ProductionCsid::binary_security_token)))
        .def("certificate", std::move(maybe_op_unwrap(&_native::ProductionCsid::certificate)), "The certificate in the binary security token, to sign invoices with or to check its expiry.")
        .def_static("decode_response", std::move(maybe_op_unwrap(&_native::ProductionCsid::decode_response)), "environment"_a, "status"_a, "body"_a, "Decode the response to a first production credential request from its HTTP\nstatus and body, for example one stored before a restart. Decode a renewal\nwith `RenewalOutcome` instead. `environment` is the one the request went to:\nthe response does not say it. The body has the token and secret, so protect\nit like the credentials.")
        .def("env", std::move(maybe_op_unwrap(&_native::ProductionCsid::env)))
        .def_static("new", std::move(maybe_op_unwrap(&_native::ProductionCsid::new_)), "environment"_a, "request_id"_a= nb::none(), "token"_a, "secret"_a)
        .def("request_id", &_native::ProductionCsid::request_id)
        .def("secret", std::move(maybe_op_unwrap(&_native::ProductionCsid::secret)));
}

} 