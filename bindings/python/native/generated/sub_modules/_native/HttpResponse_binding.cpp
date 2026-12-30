#include "diplomat_nanobind_common.hpp"


#include "HttpResponse.hpp"

namespace _native {
void add_HttpResponse_binding(nb::module_ mod) {
    PyType_Slot _native_HttpResponse_slots[] = {
        {Py_tp_free, (void *)_native::HttpResponse::operator delete },
        {Py_tp_dealloc, (void *)diplomat_tp_dealloc},
        {0, nullptr}};
    
    nb::class_<_native::HttpResponse> opaque(mod, "HttpResponse", nb::type_slots(_native_HttpResponse_slots), "An HTTP response as it arrived, before it is decoded. Store its status and body, with\nthe operation or environment of the request, to decode it again later.\n\nThe body can have an invoice, or the token and secret of new credentials, so protect\nit and keep it out of your logs.");
    opaque
        .def("body", std::move(maybe_op_unwrap(&_native::HttpResponse::body)), "The exact bytes of the body, or those that arrived if it is not complete.")
        .def("exceeded_limit", &_native::HttpResponse::exceeded_limit, "The limit in bytes, if the body was not read to the end because it is larger than\nthat, or null: for a complete body and for one that broke off. Store it with an\nincomplete response, because the two give different errors.")
        .def("header", &_native::HttpResponse::header, "name"_a, "The first header with this name, in any case, or null when there is none.")
        .def("headers_json", std::move(maybe_op_unwrap(&_native::HttpResponse::headers_json)), "Every header, as a JSON list of name and value pairs.")
        .def_static("interrupted", std::move(maybe_op_unwrap(&_native::HttpResponse::interrupted)), "status"_a, "headers_json"_a, "body"_a, "message"_a)
        .def("is_complete", &_native::HttpResponse::is_complete, "Whether the whole body was read. It is not if the connection broke, the request\ntimed out or the body is larger than the limit. If you store an incomplete response,\nstore that it is incomplete too.")
        .def_static("received", std::move(maybe_op_unwrap(&_native::HttpResponse::received)), "status"_a, "headers_json"_a, "body"_a)
        .def("retry_after_seconds", &_native::HttpResponse::retry_after_seconds, "How many seconds the server asks you to wait, from the `Retry-After` header, or\nnull when it does not say.")
        .def("status", &_native::HttpResponse::status, "The HTTP status.")
        .def_static("too_large", std::move(maybe_op_unwrap(&_native::HttpResponse::too_large)), "status"_a, "headers_json"_a, "body"_a, "limit"_a);
}

} 