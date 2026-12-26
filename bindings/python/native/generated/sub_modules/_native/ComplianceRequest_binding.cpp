#include "diplomat_nanobind_common.hpp"


#include "ComplianceRequest.hpp"
#include "HttpResponse.hpp"

namespace _native {
void add_ComplianceRequest_binding(nb::module_ mod) {
    PyType_Slot _native_ComplianceRequest_slots[] = {
        {Py_tp_free, (void *)_native::ComplianceRequest::operator delete },
        {Py_tp_dealloc, (void *)diplomat_tp_dealloc},
        {0, nullptr}};
    
    nb::class_<_native::ComplianceRequest> opaque(mod, "ComplianceRequest", nb::type_slots(_native_ComplianceRequest_slots), "Owned request and decoding context; contains credentials.");
    opaque
        .def("body", std::move(maybe_op_unwrap(&_native::ComplianceRequest::body)))
        .def("decode", std::move(maybe_op_unwrap(&_native::ComplianceRequest::decode)), "status"_a, "body"_a)
        .def("decode_response", std::move(maybe_op_unwrap(&_native::ComplianceRequest::decode_response)), "response"_a, "Decode a response from `ZatcaClient.send`. A body that is not complete is a network\nerror, unless the status says enough.")
        .def("endpoint", std::move(maybe_op_unwrap(&_native::ComplianceRequest::endpoint)), "For `ZatcaClient::ensure_endpoint`.")
        .def("env", std::move(maybe_op_unwrap(&_native::ComplianceRequest::env)), "The environment of this request. Store it with the response to decode that later\nwith `ComplianceCsid`.")
        .def("headers_json", std::move(maybe_op_unwrap(&_native::ComplianceRequest::headers_json)))
        .def("method", std::move(maybe_op_unwrap(&_native::ComplianceRequest::method)))
        .def("url", std::move(maybe_op_unwrap(&_native::ComplianceRequest::url)));
}

} 