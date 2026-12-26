#include "diplomat_nanobind_common.hpp"


#include "ChainPosition.hpp"
#include "SignedInvoice.hpp"

namespace _native {
void add_SignedInvoice_binding(nb::module_ mod) {
    PyType_Slot _native_SignedInvoice_slots[] = {
        {Py_tp_free, (void *)_native::SignedInvoice::operator delete },
        {Py_tp_dealloc, (void *)diplomat_tp_dealloc},
        {0, nullptr}};
    
    nb::class_<_native::SignedInvoice> opaque(mod, "SignedInvoice", nb::type_slots(_native_SignedInvoice_slots));
    opaque
        .def("cert_hash", std::move(maybe_op_unwrap(&_native::SignedInvoice::cert_hash)))
        .def("compute_invoice_hash", std::move(maybe_op_unwrap(&_native::SignedInvoice::compute_invoice_hash)), "The Base64 invoice hash, calculated from the signed XML on each call. It always\nequals the stored hash, which needs no calculation.")
        .def("data", std::move(maybe_op_unwrap(&_native::SignedInvoice::data)))
        .def("ensure_chain_position", std::move(maybe_op_unwrap(&_native::SignedInvoice::ensure_chain_position)), "position"_a, "Fail unless the invoice has the position's counter and previous hash.\n\nThe error has an issue for each value that differs. Nothing else is checked.")
        .def_static("from_file", std::move(maybe_op_unwrap(&_native::SignedInvoice::from_file)), "value"_a)
        .def_static("from_submission_json", std::move(maybe_op_unwrap(&_native::SignedInvoice::from_submission_json)), "json"_a, "Read a signed invoice from its submission JSON, as version 0.5.0 or later wrote it,\nhere or with `fatoora invoice-request`. The invoice keeps the exact XML and passes the\nsame checks as signed XML. The UUID and the hash in the JSON must be those of the XML.\nChanges that the invoice hash leaves out, such as other line endings or comments, are\nnot noticed.")
        .def_static("from_xml", std::move(maybe_op_unwrap(&_native::SignedInvoice::from_xml)), "value"_a)
        .def("hash", std::move(maybe_op_unwrap(&_native::SignedInvoice::hash)), "Deprecated: the former name of `compute_invoice_hash`.")
        .def("into_xml", std::move(maybe_op_unwrap(&_native::SignedInvoice::into_xml)))
        .def("invoice_hash", std::move(maybe_op_unwrap(&_native::SignedInvoice::invoice_hash)), "The Base64 invoice hash stored in the signed XML. The next invoice needs it as its\nprevious invoice hash. Signing and reading signed XML fail unless it matches the\ncontent. ZATCA's clearance does not change it.")
        .def("issuer", std::move(maybe_op_unwrap(&_native::SignedInvoice::issuer)))
        .def("public_key", std::move(maybe_op_unwrap(&_native::SignedInvoice::public_key)), "The public key of the signing certificate as Base64 DER text, not a `PublicKey`.")
        .def("qr_code", std::move(maybe_op_unwrap(&_native::SignedInvoice::qr_code)))
        .def("serial", std::move(maybe_op_unwrap(&_native::SignedInvoice::serial)))
        .def("signature", std::move(maybe_op_unwrap(&_native::SignedInvoice::signature)))
        .def("signed_props_hash", std::move(maybe_op_unwrap(&_native::SignedInvoice::signed_props_hash)))
        .def("signing_time", std::move(maybe_op_unwrap(&_native::SignedInvoice::signing_time)))
        .def("to_submission_json", std::move(maybe_op_unwrap(&_native::SignedInvoice::to_submission_json)), "The JSON body that ZATCA receives when the invoice is reported, cleared or checked for\ncompliance: the invoice hash, the UUID and the exact signed XML in Base64. It has no\ncredentials, but it does contain the whole invoice, so do not log it. The order of the\nfields and the spacing may change between versions of this library.")
        .def("to_xml_base64", std::move(maybe_op_unwrap(&_native::SignedInvoice::to_xml_base64)))
        .def("totals", std::move(maybe_op_unwrap(&_native::SignedInvoice::totals)))
        .def("validate_for_issuance", std::move(maybe_op_unwrap(&_native::SignedInvoice::validate_for_issuance)), "position"_a, "evaluated_at"_a= nb::none(), "Check the invoice strictly, as the last step before you issue and send it.\n\nRuns every stage of the local ZATCA profile that applies, and checks that the invoice\nhas the counter and previous hash of `position`, and that the signing certificate\nhas the VAT number of the seller (the buyer, if self-billed), permits this type of\ninvoice and is within its validity period. A certificate that states no VAT number\nor no invoice types gives a warning.\n\nFails with a validation error if a check finds an error. The error has every\nfinding and the report.\n\n`evaluated_at` is the RFC 3339 time for the time-dependent rules and the\ncertificate, now if absent. Success does not mean that ZATCA accepts the invoice.")
        .def("xml", std::move(maybe_op_unwrap(&_native::SignedInvoice::xml)))
        .def("zatca_key_signature", std::move(maybe_op_unwrap(&_native::SignedInvoice::zatca_key_signature)), "Base64 signature value of the signing certificate, or null when absent.")
        .def("zatca_key_signature_present", std::move(maybe_op_unwrap(&_native::SignedInvoice::zatca_key_signature_present)), "Whether the invoice carries a ZATCA key signature.");
}

} 