#include "diplomat_nanobind_common.hpp"


#include "CsrProperties.hpp"
#include "Environment.hpp"
#include "PublicKey.hpp"
#include "SigningKey.hpp"

namespace _native {
void add_CsrProperties_binding(nb::module_ mod) {
    PyType_Slot _native_CsrProperties_slots[] = {
        {Py_tp_free, (void *)_native::CsrProperties::operator delete },
        {Py_tp_dealloc, (void *)diplomat_tp_dealloc},
        {0, nullptr}};
    
    nb::class_<_native::CsrProperties> opaque(mod, "CsrProperties", nb::type_slots(_native_CsrProperties_slots));
    opaque
        .def("begin_signing", std::move(maybe_op_unwrap(&_native::CsrProperties::begin_signing)), "public_key"_a, "env"_a, "Prepare a CSR for a key held by an external signer (HSM, KMS, ...).")
        .def("build", std::move(maybe_op_unwrap(&_native::CsrProperties::build)), "key"_a, "env"_a)
        .def_static("from_file", std::move(maybe_op_unwrap(&_native::CsrProperties::from_file)), "path"_a, "Load a `csr.*` properties file, mirroring core `CsrProperties::from_file`.")
        .def_static("from_str", std::move(maybe_op_unwrap(&_native::CsrProperties::from_str)), "properties"_a, "Parse `csr.*` properties text, mirroring core `CsrProperties::from_str`.")
        .def_static("new", std::move(maybe_op_unwrap(&_native::CsrProperties::new_)), "common_name"_a, "serial_number"_a, "organization_identifier"_a, "organization_unit_name"_a, "organization_name"_a, "country_name"_a, "invoice_type"_a, "location_address"_a, "industry_business_category"_a);
}

} 