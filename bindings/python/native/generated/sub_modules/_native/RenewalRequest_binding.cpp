#include "diplomat_nanobind_common.hpp"


#include "HttpResponse.hpp"
#include "RenewalRequest.hpp"

namespace _native {
void add_RenewalRequest_binding(nb::module_ mod) {
    PyType_Slot _native_RenewalRequest_slots[] = {
        {Py_tp_free, (void *)_native::RenewalRequest::operator delete },
        {Py_tp_dealloc, (void *)diplomat_tp_dealloc},
        {0, nullptr}};
    
    nb::class_<_native::RenewalRequest> opaque(mod, "RenewalRequest", nb::type_slots(_native_RenewalRequest_slots), "Owned request and decoding context; contains credentials.");
    opaque
        .def("body", std::move(maybe_op_unwrap(&_native::RenewalRequest::body)))
        .def("decode", std::move(maybe_op_unwrap(&_native::RenewalRequest::decode)), "status"_a, "body"_a)
        .def("decode_response", std::move(maybe_op_unwrap(&_native::RenewalRequest::decode_response)), "response"_a, "Decode a response from `ZatcaClient.send`. A body that is not complete is a network\nerror, unless the status says enough.")
        .def("endpoint", std::move(maybe_op_unwrap(&_native::RenewalRequest::endpoint)), "For `ZatcaClient::ensure_endpoint`.")
        .def("env", std::move(maybe_op_unwrap(&_native::RenewalRequest::env)), "The environment of this request. Store it with the response to decode that later\nwith `RenewalOutcome`.")
        .def("headers_json", std::move(maybe_op_unwrap(&_native::RenewalRequest::headers_json)))
        .def("method", std::move(maybe_op_unwrap(&_native::RenewalRequest::method)))
        .def("url", std::move(maybe_op_unwrap(&_native::RenewalRequest::url)));
}

} 