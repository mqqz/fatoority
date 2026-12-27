#include "diplomat_nanobind_common.hpp"


#include "ClearanceMode.hpp"
#include "ComplianceCsid.hpp"
#include "ComplianceRequest.hpp"
#include "Config.hpp"
#include "Csr.hpp"
#include "InvoiceRequest.hpp"
#include "ProductionCsid.hpp"
#include "ProductionRequest.hpp"
#include "RenewalRequest.hpp"
#include "SignedInvoice.hpp"
#include "ZatcaClient.hpp"

namespace _native {
void add_ZatcaClient_binding(nb::module_ mod) {
    PyType_Slot _native_ZatcaClient_slots[] = {
        {Py_tp_free, (void *)_native::ZatcaClient::operator delete },
        {Py_tp_dealloc, (void *)diplomat_tp_dealloc},
        {0, nullptr}};
    
    nb::class_<_native::ZatcaClient> opaque(mod, "ZatcaClient", nb::type_slots(_native_ZatcaClient_slots));
    opaque
        .def("check_invoice_compliance", std::move(maybe_op_unwrap(&_native::ZatcaClient::check_invoice_compliance)), "invoice"_a, "credentials"_a)
        .def("clear_standard_invoice", std::move(maybe_op_unwrap(&_native::ZatcaClient::clear_standard_invoice)), "invoice"_a, "credentials"_a, "clearance_mode"_a, "accept_language"_a= nb::none(), "Clear a standard invoice, credit note or debit note.\n\nIf ZATCA says that clearance is disabled, `BindingError::is_clearance_disabled` is\ntrue for the error. Then pass the same invoice to `report_standard_invoice`. Only the\nEnglish message is recognised, so leave `accept_language` unset, or `en`.")
        .def("connect_timeout_ms", &_native::ZatcaClient::connect_timeout_ms)
        .def("ensure_endpoint", std::move(maybe_op_unwrap(&_native::ZatcaClient::ensure_endpoint)), "endpoint"_a, "Refuse a request that a client with another endpoint prepared, for the languages\nthat send the requests themselves.")
        .def("max_response_bytes", &_native::ZatcaClient::max_response_bytes)
        .def_static("new", std::move(maybe_op_unwrap(&_native::ZatcaClient::new_)), "config"_a)
        .def("prepare_check_invoice_compliance", std::move(maybe_op_unwrap(&_native::ZatcaClient::prepare_check_invoice_compliance)), "invoice"_a, "credentials"_a)
        .def("prepare_clear_standard_invoice", std::move(maybe_op_unwrap(&_native::ZatcaClient::prepare_clear_standard_invoice)), "invoice"_a, "credentials"_a, "clearance_mode"_a, "accept_language"_a= nb::none(), "Prepare the clearance of a standard invoice, to send it yourself. Leave\n`accept_language` unset, or `en`: that clearance is disabled is only recognised in\nEnglish.")
        .def("prepare_renew_csid", std::move(maybe_op_unwrap(&_native::ZatcaClient::prepare_renew_csid)), "credentials"_a, "csr"_a, "otp"_a, "accept_language"_a= nb::none(), "Prepare the renewal of production credentials, to send it yourself.\n\n`accept_language` is the language of ZATCA's messages: `en`, the default, or `ar`, with\nor without a region. Another value is an invalid input error.")
        .def("prepare_report_simplified_invoice", std::move(maybe_op_unwrap(&_native::ZatcaClient::prepare_report_simplified_invoice)), "invoice"_a, "credentials"_a, "clearance_mode"_a, "accept_language"_a= nb::none(), "Prepare the report of a simplified invoice, to send it yourself.\n\n`accept_language` is the language of ZATCA's messages: `en`, the default, or `ar`, with\nor without a region. Another value is an invalid input error.")
        .def("prepare_report_standard_invoice", std::move(maybe_op_unwrap(&_native::ZatcaClient::prepare_report_standard_invoice)), "invoice"_a, "credentials"_a, "accept_language"_a= nb::none(), "Prepare the report of a standard invoice while ZATCA has disabled clearance, to send\nit yourself. Use it only after the clearance of this invoice failed with an error for\nwhich `BindingError::is_clearance_disabled` is true, and pass the same signed invoice.\nHTTP 409 is an error here, although the invoice may already be reported.\n\n`accept_language` is the language of ZATCA's messages: `en`, the default, or `ar`, with\nor without a region. Another value is an invalid input error.")
        .def("prepare_request_compliance_csid", std::move(maybe_op_unwrap(&_native::ZatcaClient::prepare_request_compliance_csid)), "csr"_a, "otp"_a)
        .def("prepare_request_production_csid", std::move(maybe_op_unwrap(&_native::ZatcaClient::prepare_request_production_csid)), "credentials"_a)
        .def("renew_csid", std::move(maybe_op_unwrap(&_native::ZatcaClient::renew_csid)), "credentials"_a, "csr"_a, "otp"_a, "accept_language"_a= nb::none(), "Renew production credentials with a new CSR and one-time password.\n\n`accept_language` is the language of ZATCA's messages: `en`, the default, or `ar`, with\nor without a region. Another value is an invalid input error.")
        .def("report_simplified_invoice", std::move(maybe_op_unwrap(&_native::ZatcaClient::report_simplified_invoice)), "invoice"_a, "credentials"_a, "clearance_mode"_a, "accept_language"_a= nb::none(), "Report a simplified invoice.\n\n`accept_language` is the language of ZATCA's messages: `en`, the default, or `ar`, with\nor without a region. Another value is an invalid input error.")
        .def("report_standard_invoice", std::move(maybe_op_unwrap(&_native::ZatcaClient::report_standard_invoice)), "invoice"_a, "credentials"_a, "accept_language"_a= nb::none(), "Report a standard invoice, credit note or debit note while ZATCA has disabled\nclearance. The response has no cleared invoice.\n\nUse it only after `clear_standard_invoice` failed for this invoice with an error for\nwhich `BindingError::is_clearance_disabled` is true, and pass the same signed invoice.\nHTTP 409 is an error here: ZATCA describes it as a duplicate only for simplified\ninvoices. The invoice may already be reported, so read the message.\n\n`accept_language` is the language of ZATCA's messages: `en`, the default, or `ar`, with\nor without a region. Another value is an invalid input error.")
        .def("request_compliance_csid", std::move(maybe_op_unwrap(&_native::ZatcaClient::request_compliance_csid)), "csr"_a, "otp"_a)
        .def("request_production_csid", std::move(maybe_op_unwrap(&_native::ZatcaClient::request_production_csid)), "credentials"_a)
        .def("send_compliance_request", std::move(maybe_op_unwrap(&_native::ZatcaClient::send_compliance_request)), "request"_a, "Send the request once and return the response before it is decoded, whatever its\nstatus is. Store it, then pass it to `decode_response` of the request.")
        .def("send_invoice_request", std::move(maybe_op_unwrap(&_native::ZatcaClient::send_invoice_request)), "request"_a, "Send the request once and return the response before it is decoded, whatever its\nstatus is. Store it, then pass it to `decode_response` of the request.")
        .def("send_production_request", std::move(maybe_op_unwrap(&_native::ZatcaClient::send_production_request)), "request"_a, "Send the request once and return the response before it is decoded, whatever its\nstatus is. Store it, then pass it to `decode_response` of the request.")
        .def("send_renewal_request", std::move(maybe_op_unwrap(&_native::ZatcaClient::send_renewal_request)), "request"_a, "Send the request once and return the response before it is decoded, whatever its\nstatus is. Store it, then pass it to `decode_response` of the request.")
        .def("timeout_ms", &_native::ZatcaClient::timeout_ms)
        .def_static("with_timeout", std::move(maybe_op_unwrap(&_native::ZatcaClient::with_timeout)), "config"_a, "timeout_ms"_a, "Create a client whose requests fail with a network error after\nthe given number of milliseconds. Zero is rejected.");
    
    // Blocking operations release the GIL; the Python facade locks all input owners.
    opaque.def("_blocking_request_compliance_csid", maybe_op_unwrap(&_native::ZatcaClient::request_compliance_csid), nb::call_guard<nb::gil_scoped_release>());
    opaque.def("_blocking_request_production_csid", maybe_op_unwrap(&_native::ZatcaClient::request_production_csid), nb::call_guard<nb::gil_scoped_release>());
    opaque.def("_blocking_renew_csid", maybe_op_unwrap(&_native::ZatcaClient::renew_csid), nb::call_guard<nb::gil_scoped_release>());
    opaque.def("_blocking_check_invoice_compliance", maybe_op_unwrap(&_native::ZatcaClient::check_invoice_compliance), nb::call_guard<nb::gil_scoped_release>());
    opaque.def("_blocking_report_simplified_invoice", maybe_op_unwrap(&_native::ZatcaClient::report_simplified_invoice), nb::call_guard<nb::gil_scoped_release>());
    opaque.def("_blocking_clear_standard_invoice", maybe_op_unwrap(&_native::ZatcaClient::clear_standard_invoice), nb::call_guard<nb::gil_scoped_release>());
    opaque.def("_blocking_report_standard_invoice", maybe_op_unwrap(&_native::ZatcaClient::report_standard_invoice), nb::call_guard<nb::gil_scoped_release>());
    opaque.def("_blocking_send_invoice_request", maybe_op_unwrap(&_native::ZatcaClient::send_invoice_request), nb::call_guard<nb::gil_scoped_release>());
    opaque.def("_blocking_send_compliance_request", maybe_op_unwrap(&_native::ZatcaClient::send_compliance_request), nb::call_guard<nb::gil_scoped_release>());
    opaque.def("_blocking_send_production_request", maybe_op_unwrap(&_native::ZatcaClient::send_production_request), nb::call_guard<nb::gil_scoped_release>());
    opaque.def("_blocking_send_renewal_request", maybe_op_unwrap(&_native::ZatcaClient::send_renewal_request), nb::call_guard<nb::gil_scoped_release>());
    
}

} 