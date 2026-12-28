#include "diplomat_nanobind_common.hpp"


#include "IssuanceReport.hpp"

namespace _native {
void add_IssuanceReport_binding(nb::module_ mod) {
    PyType_Slot _native_IssuanceReport_slots[] = {
        {Py_tp_free, (void *)_native::IssuanceReport::operator delete },
        {Py_tp_dealloc, (void *)diplomat_tp_dealloc},
        {0, nullptr}};
    
    nb::class_<_native::IssuanceReport> opaque(mod, "IssuanceReport", nb::type_slots(_native_IssuanceReport_slots), "Everything one run of the checks before issuance established, whether it passed or not.\n\nThis is the record to store. Its outcome is the verdict on the whole run, and its\nfindings include those about the counter and the certificate, which the profile report\nalone does not have.");
    opaque
        .def("additional_finding", std::move(maybe_op_unwrap(&_native::IssuanceReport::additional_finding)), "index"_a, "The finding at `index` of the checks that the profile does not have, about the\ncounter and the certificate; errors and warnings.")
        .def("additional_findings_len", &_native::IssuanceReport::additional_findings_len)
        .def("outcome", &_native::IssuanceReport::outcome, "The verdict on the whole run.")
        .def("profile_report", std::move(maybe_op_unwrap(&_native::IssuanceReport::profile_report)), "The report of the ZATCA profile alone, with the profile, the evaluation time and the\ncoverage of each stage. It is not the verdict: it can be valid in a rejected run,\nwhen only the counter or the certificate is wrong.")
        .def("to_json", std::move(maybe_op_unwrap(&_native::IssuanceReport::to_json)), "The report serialized as JSON: `schema_version`, `outcome`, `profile_report` and\n`additional_findings`.");
}

} 