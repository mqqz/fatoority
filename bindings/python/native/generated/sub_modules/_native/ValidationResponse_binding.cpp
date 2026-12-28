#include "diplomat_nanobind_common.hpp"


#include "HttpResponse.hpp"
#include "InvoiceOperation.hpp"
#include "SignedInvoice.hpp"
#include "ValidationResponse.hpp"

namespace _native {
void add_ValidationResponse_binding(nb::module_ mod) {
    PyType_Slot _native_ValidationResponse_slots[] = {
        {Py_tp_free, (void *)_native::ValidationResponse::operator delete },
        {Py_tp_dealloc, (void *)diplomat_tp_dealloc},
        {0, nullptr}};
    
    nb::class_<_native::ValidationResponse> opaque(mod, "ValidationResponse", nb::type_slots(_native_ValidationResponse_slots));
    opaque
        .def("clearance_status", &_native::ValidationResponse::clearance_status, "The parsed `clearanceStatus`, or null when the response has none.")
        .def("clearance_status_raw", &_native::ValidationResponse::clearance_status_raw, "The `clearanceStatus` exactly as ZATCA sent it, or null when absent.")
        .def("cleared_invoice_base64", &_native::ValidationResponse::cleared_invoice_base64)
        .def("cleared_invoice_xml", std::move(maybe_op_unwrap(&_native::ValidationResponse::cleared_invoice_xml)), "The decoded cleared invoice, or null when the response has none.\nFails when the content is not base64-encoded UTF-8 text without NUL, or when the body\nof a duplicate cannot be read.")
        .def("cleared_invoice_xml_present", &_native::ValidationResponse::cleared_invoice_xml_present, "Whether the response carries a cleared invoice, or one that cannot be read.")
        .def_static("decode_http_response", std::move(maybe_op_unwrap(&_native::ValidationResponse::decode_http_response)), "operation"_a, "response"_a, "Decode the response to `operation`, also if its body is not complete, by the same\nrules as the prepared request. An incomplete response is never accepted and never\na duplicate: it is a network error if the body matters, and otherwise the error of\nits status.")
        .def_static("decode_response", std::move(maybe_op_unwrap(&_native::ValidationResponse::decode_response)), "operation"_a, "status"_a, "body"_a, "Decode the response to `operation` from its HTTP status and body, for example\none stored before a restart. The result is the same as from the client or the\nprepared request. A status or operation inside the body is ignored. The body has to\nbe complete.")
        .def("ensure_accepted", std::move(maybe_op_unwrap(&_native::ValidationResponse::ensure_accepted)))
        .def("http_status", &_native::ValidationResponse::http_status)
        .def("match_cleared_invoice", std::move(maybe_op_unwrap(&_native::ValidationResponse::match_cleared_invoice)), "submitted"_a, "Get the cleared invoice, after checking that ZATCA accepted it and that it is the\nsubmitted one.\n\nNull means that ZATCA accepted the invoice and did not return it. Look for the cleared\ninvoice in an earlier response, and do not give the buyer the XML that you submitted.\n\nFails unless ZATCA accepted the clearance request, and the returned invoice has the\nsame UUID and invoice hash, a new signature, and a QR code that belongs to both. A\nduplicate works too, and fails if its body cannot be read. An error of the details type\n`api_cleared_invoice` does not mean that ZATCA rejected the invoice.")
        .def("outcome", &_native::ValidationResponse::outcome)
        .def("qr_buyer_status", &_native::ValidationResponse::qr_buyer_status)
        .def("qr_seller_status", &_native::ValidationResponse::qr_seller_status)
        .def("reporting_status", &_native::ValidationResponse::reporting_status, "The parsed `reportingStatus`, or null when the response has none.")
        .def("reporting_status_raw", &_native::ValidationResponse::reporting_status_raw, "The `reportingStatus` exactly as ZATCA sent it, or null when absent.")
        .def("should_resend_to_confirm", &_native::ValidationResponse::should_resend_to_confirm, "Whether ZATCA may have the reported or cleared invoice, and sending the same signed\nXML again is the way to find out: the outcome is unknown. If the second answer is the\nsame, look into it yourself. ZATCA only recognises a duplicate for 24 hours. False\nfor a compliance check, which neither reports nor clears the invoice. The library\nnever sends anything again on its own.")
        .def("validation_results", std::move(maybe_op_unwrap(&_native::ValidationResponse::validation_results)));
}

} 