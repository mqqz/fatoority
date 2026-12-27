#include "diplomat_nanobind_common.hpp"


#include "Certificate.hpp"
#include "Xml.hpp"

namespace _native {
void add_Xml_binding(nb::module_ mod) {
    PyType_Slot _native_Xml_slots[] = {
        {Py_tp_free, (void *)_native::Xml::operator delete },
        {Py_tp_dealloc, (void *)diplomat_tp_dealloc},
        {0, nullptr}};
    
    nb::class_<_native::Xml> opaque(mod, "Xml", nb::type_slots(_native_Xml_slots));
    opaque
        .def_static("begin_signing", std::move(maybe_op_unwrap(&_native::Xml::begin_signing)), "xml"_a, "certificate"_a, "Prepare invoice XML for an external signer (HSM, KMS, ...).")
        .def_static("begin_signing_at", std::move(maybe_op_unwrap(&_native::Xml::begin_signing_at)), "xml"_a, "certificate"_a, "signing_time"_a, "`begin_signing` at a time that you give (RFC 3339) instead of the time of the system\nclock. The certificate must be valid at that time, and it is the signing time in\nthe invoice. For an application that decides with another clock, such as its\ndatabase, and for tests. JavaScript's `begin_signing` passes the time of the host,\nbecause WASM has no clock.")
        .def_static("compute_invoice_hash", std::move(maybe_op_unwrap(&_native::Xml::compute_invoice_hash)), "xml"_a, "The Base64 invoice hash of invoice XML, signed or not. This is not a\nchecksum of the text: the signature and the QR code are left out. It does not\ncheck the signature or the hash inside the invoice.")
        .def_static("hash", std::move(maybe_op_unwrap(&_native::Xml::hash)), "xml"_a, "Deprecated: the former name of `compute_invoice_hash`.")
        .def_static("validate", std::move(maybe_op_unwrap(&_native::Xml::validate)), "xml"_a, "Check the XML against the UBL schema and business rules, mirroring core\n`Validator::validate_xml`. Returns true or a validation error.")
        .def_static("validate_zatca", std::move(maybe_op_unwrap(&_native::Xml::validate_zatca)), "xml"_a, "options_json"_a= nb::none(), "Run the local ZATCA validation profile and return its owned report.\n\nInspect `is_valid` before acceptance. Options default when absent;\n`options_json` is limited to 4 KiB. Validation needs no configuration:\nit mirrors the stateless core `Validator::validate_zatca`.");
}

} 