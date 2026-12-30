#include "diplomat_nanobind_common.hpp"


#include "Certificate.hpp"

namespace _native {
void add_Certificate_binding(nb::module_ mod) {
    PyType_Slot _native_Certificate_slots[] = {
        {Py_tp_free, (void *)_native::Certificate::operator delete },
        {Py_tp_dealloc, (void *)diplomat_tp_dealloc},
        {0, nullptr}};
    
    nb::class_<_native::Certificate> opaque(mod, "Certificate", nb::type_slots(_native_Certificate_slots), "One X.509 certificate, such as a ZATCA CSID.");
    opaque
        .def_static("from_binary_security_token", std::move(maybe_op_unwrap(&_native::Certificate::from_binary_security_token)), "token"_a, "Read the certificate in a stored `binarySecurityToken`, which ZATCA encodes in\nBase64 twice. Any other form is an error. With credentials, use their `certificate`.")
        .def_static("from_der", std::move(maybe_op_unwrap(&_native::Certificate::from_der)), "der"_a)
        .def_static("from_pem", std::move(maybe_op_unwrap(&_native::Certificate::from_pem)), "pem"_a)
        .def("invoice_types", &_native::Certificate::invoice_types, "Invoice-type flags from the SAN directory name `title`, such as `1100`, if present.")
        .def("issuer", std::move(maybe_op_unwrap(&_native::Certificate::issuer)), "Issuer distinguished name (RFC 4514).")
        .def("not_after", std::move(maybe_op_unwrap(&_native::Certificate::not_after)), "End of the validity period (inclusive), RFC 3339 in UTC.")
        .def("not_before", std::move(maybe_op_unwrap(&_native::Certificate::not_before)), "Start of the validity period, RFC 3339 in UTC.")
        .def("permits_simplified_invoices", &_native::Certificate::permits_simplified_invoices)
        .def("permits_standard_invoices", &_native::Certificate::permits_standard_invoices)
        .def("public_key", std::move(maybe_op_unwrap(&_native::Certificate::public_key)), "The public key. An error if it is not a secp256k1 key.")
        .def("public_key_spki_der", std::move(maybe_op_unwrap(&_native::Certificate::public_key_spki_der)), "The DER `SubjectPublicKeyInfo` of the key, whatever kind of key it is. Two\ncertificates have the same key when these bytes are the same. `public_key` only\nreads a secp256k1 key; the certificate on a cleared invoice can have another kind.")
        .def("serial_number", std::move(maybe_op_unwrap(&_native::Certificate::serial_number)), "Serial number in decimal.")
        .def("subject", std::move(maybe_op_unwrap(&_native::Certificate::subject)), "Subject distinguished name (RFC 4514).")
        .def("to_der", std::move(maybe_op_unwrap(&_native::Certificate::to_der)))
        .def("to_pem", std::move(maybe_op_unwrap(&_native::Certificate::to_pem)))
        .def("vat_number", &_native::Certificate::vat_number, "VAT registration number from the SAN directory name `UID`, if present.");
}

} 