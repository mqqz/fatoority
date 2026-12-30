#include "diplomat_nanobind_common.hpp"


#include "Environment.hpp"
#include "HttpResponse.hpp"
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
        .def_static("decode_response", std::move(maybe_op_unwrap(&_native::ProductionCsid::decode_response)), "environment"_a, "response"_a, "Decode the response to a first production credential request, for example one stored\nbefore a restart. Decode a renewal with `RenewalOutcome` instead.\n`environment` is the one the request went to: the response does not say it. An error\nstatus is read from the status alone if the body is not complete. The body has the\ntoken and secret, so protect it like the credentials.")
        .def("env", std::move(maybe_op_unwrap(&_native::ProductionCsid::env)))
        .def_static("new", std::move(maybe_op_unwrap(&_native::ProductionCsid::new_)), "environment"_a, "request_id"_a= nb::none(), "token"_a, "secret"_a)
        .def("request_id", &_native::ProductionCsid::request_id)
        .def("secret", std::move(maybe_op_unwrap(&_native::ProductionCsid::secret)));
}

} 