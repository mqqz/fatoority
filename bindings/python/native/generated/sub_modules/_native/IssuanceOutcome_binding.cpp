#include "diplomat_nanobind_common.hpp"


#include "IssuanceOutcome.hpp"

namespace _native {
void add_IssuanceOutcome_binding(nb::module_ mod) {
    nb::class_<_native::IssuanceOutcome> e_class(mod, "IssuanceOutcome", "How the checks before issuance ended.");
    
        nb::enum_<_native::IssuanceOutcome::Value> enumerator(e_class, "IssuanceOutcome");
        enumerator
            .value("Incomplete", _native::IssuanceOutcome::Incomplete, "Validation stopped before every check was complete, so nothing is established: the\ninvoice is neither passed nor rejected.")
            .value("Passed", _native::IssuanceOutcome::Passed, "Every check completed and none found an error.")
            .value("Rejected", _native::IssuanceOutcome::Rejected, "The checks ran and at least one found an error.")
            .export_values();
    
        e_class
            .def(nb::init_implicit<_native::IssuanceOutcome::Value>())
            .def(nb::self == _native::IssuanceOutcome::Value())
            .def("__repr__", [](const _native::IssuanceOutcome& self){
                return nb::str(nb::cast(_native::IssuanceOutcome::Value(self)));
            });
}

} 