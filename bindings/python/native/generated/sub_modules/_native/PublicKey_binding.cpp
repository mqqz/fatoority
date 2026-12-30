#include "diplomat_nanobind_common.hpp"


#include "PublicKey.hpp"

namespace _native {
void add_PublicKey_binding(nb::module_ mod) {
    PyType_Slot _native_PublicKey_slots[] = {
        {Py_tp_free, (void *)_native::PublicKey::operator delete },
        {Py_tp_dealloc, (void *)diplomat_tp_dealloc},
        {0, nullptr}};
    
    nb::class_<_native::PublicKey> opaque(mod, "PublicKey", nb::type_slots(_native_PublicKey_slots), "A secp256k1 public key, from a certificate or for building a CSR for an external key.");
    opaque
        .def_static("from_sec1", std::move(maybe_op_unwrap(&_native::PublicKey::from_sec1)), "point"_a, "SEC1 point, uncompressed (65 bytes) or compressed (33 bytes).")
        .def_static("from_spki_der", std::move(maybe_op_unwrap(&_native::PublicKey::from_spki_der)), "der"_a, "DER `SubjectPublicKeyInfo`, as returned by AWS KMS.")
        .def_static("from_spki_pem", std::move(maybe_op_unwrap(&_native::PublicKey::from_spki_pem)), "pem"_a, "PEM `SubjectPublicKeyInfo` (`BEGIN PUBLIC KEY`).")
        .def("to_sec1", std::move(maybe_op_unwrap(&_native::PublicKey::to_sec1)), "Uncompressed SEC1 point: the byte 4, then X and Y (65 bytes).")
        .def("to_spki_der", std::move(maybe_op_unwrap(&_native::PublicKey::to_spki_der)), "DER `SubjectPublicKeyInfo`. Two keys are the same when these bytes are.")
        .def("to_spki_pem", std::move(maybe_op_unwrap(&_native::PublicKey::to_spki_pem)), "PEM `SubjectPublicKeyInfo` (`BEGIN PUBLIC KEY`).");
}

} 