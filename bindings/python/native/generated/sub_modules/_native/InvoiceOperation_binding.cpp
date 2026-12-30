#include "diplomat_nanobind_common.hpp"


#include "InvoiceOperation.hpp"

namespace _native {
void add_InvoiceOperation_binding(nb::module_ mod) {
    nb::class_<_native::InvoiceOperation> e_class(mod, "InvoiceOperation", "The kind of invoice request a response answers, which decides how to read it.");
    
        nb::enum_<_native::InvoiceOperation::Value> enumerator(e_class, "InvoiceOperation");
        enumerator
            .value("Reporting", _native::InvoiceOperation::Reporting, "Reporting of a simplified invoice.")
            .value("Clearance", _native::InvoiceOperation::Clearance, "Clearance of a standard invoice.")
            .value("Compliance", _native::InvoiceOperation::Compliance, "A compliance check.")
            .value("StandardReporting", _native::InvoiceOperation::StandardReporting, "Reporting of a standard invoice while ZATCA has disabled clearance. Unlike for a\nsimplified invoice, HTTP 409 is an error.")
            .export_values();
    
        e_class
            .def(nb::init_implicit<_native::InvoiceOperation::Value>())
            .def(nb::self == _native::InvoiceOperation::Value())
            .def("__repr__", [](const _native::InvoiceOperation& self){
                return nb::str(nb::cast(_native::InvoiceOperation::Value(self)));
            });
}

} 