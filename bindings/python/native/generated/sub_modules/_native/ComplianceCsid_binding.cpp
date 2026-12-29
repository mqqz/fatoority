#include "diplomat_nanobind_common.hpp"


#include "ComplianceCsid.hpp"
#include "Environment.hpp"
#include "HttpResponse.hpp"

namespace _native {
void add_ComplianceCsid_binding(nb::module_ mod) {
    PyType_Slot _native_ComplianceCsid_slots[] = {
        {Py_tp_free, (void *)_native::ComplianceCsid::operator delete },
        {Py_tp_dealloc, (void *)diplomat_tp_dealloc},
        {0, nullptr}};
    
    nb::class_<_native::ComplianceCsid> opaque(mod, "ComplianceCsid", nb::type_slots(_native_ComplianceCsid_slots));
    opaque
        .def("binary_security_token", std::move(maybe_op_unwrap(&_native::ComplianceCsid::binary_security_token)))
        .def("certificate", std::move(maybe_op_unwrap(&_native::ComplianceCsid::certificate)), "The certificate in the binary security token, to sign invoices with or to check its expiry.")
        .def_static("decode_response", std::move(maybe_op_unwrap(&_native::ComplianceCsid::decode_response)), "environment"_a, "response"_a, "Decode the response to a compliance credential request, for example one stored before\na restart.\n`environment` is the one the request went to: the response does not say it. An error\nstatus is read from the status alone if the body is not complete. The body has the\ntoken and secret, so protect it like the credentials.")
        .def("env", std::move(maybe_op_unwrap(&_native::ComplianceCsid::env)))
        .def_static("new", std::move(maybe_op_unwrap(&_native::ComplianceCsid::new_)), "environment"_a, "request_id"_a= nb::none(), "token"_a, "secret"_a)
        .def("request_id", &_native::ComplianceCsid::request_id)
        .def("secret", std::move(maybe_op_unwrap(&_native::ComplianceCsid::secret)));
}

} 