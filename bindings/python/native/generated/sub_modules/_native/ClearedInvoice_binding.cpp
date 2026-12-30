#include "diplomat_nanobind_common.hpp"


#include "ClearedInvoice.hpp"

namespace _native {
void add_ClearedInvoice_binding(nb::module_ mod) {
    PyType_Slot _native_ClearedInvoice_slots[] = {
        {Py_tp_free, (void *)_native::ClearedInvoice::operator delete },
        {Py_tp_dealloc, (void *)diplomat_tp_dealloc},
        {0, nullptr}};
    
    nb::class_<_native::ClearedInvoice> opaque(mod, "ClearedInvoice", nb::type_slots(_native_ClearedInvoice_slots), "The invoice that ZATCA returned for a clearance request, matched with the submitted\none: the same content, with a new signature and QR code. Give the buyer this one.\n\nIt is not proven to come from ZATCA, and matching does not check the new signature.");
    opaque
        .def("invoice_hash", std::move(maybe_op_unwrap(&_native::ClearedInvoice::invoice_hash)), "The invoice hash of the returned XML, the same as of the submitted invoice.")
        .def("qr_code", std::move(maybe_op_unwrap(&_native::ClearedInvoice::qr_code)), "The QR code to print on the invoice, in Base64.")
        .def("signer_certificate", std::move(maybe_op_unwrap(&_native::ClearedInvoice::signer_certificate)), "The certificate that is next to the new signature in the XML, to record who signed\nor to notice that the key changed. It is read and not checked: `verify_signature`\nsays whether its key made the signature, and nothing says that it is ZATCA's.\nCompare `public_key_spki_der` of the certificates: the simulation signs with a\nP-256 key, for which `public_key` is an error. An error if the XML does not have\nexactly one certificate that can be read.")
        .def("uuid", std::move(maybe_op_unwrap(&_native::ClearedInvoice::uuid)), "The UUID, the same as in the submitted invoice.")
        .def("verify_signature", std::move(maybe_op_unwrap(&_native::ClearedInvoice::verify_signature)), "Verify the new signature with the certificate inside the XML.\n\nSuccess does not mean that the certificate is from ZATCA: its issuer, expiry and\nrevocation are not checked. This always fails for an invoice from the developer\nsandbox, whose sample certificate does not belong to the signature.")
        .def("xml", std::move(maybe_op_unwrap(&_native::ClearedInvoice::xml)), "The exact XML that ZATCA returned. Store it without changes.");
}

} 