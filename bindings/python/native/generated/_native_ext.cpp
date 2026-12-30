#include "diplomat_nanobind_common.hpp"
#include <../src/nb_internals.h>  // Required for shimming

// Forward declarations for binding add functions
namespace _native{
  
void add_ClearedInvoice_binding(nb::module_);
void add_ComplianceCsid_binding(nb::module_);
void add_ComplianceRequest_binding(nb::module_);
void add_HttpResponse_binding(nb::module_);
void add_InvoiceRequest_binding(nb::module_);
void add_ProductionCsid_binding(nb::module_);
void add_ProductionRequest_binding(nb::module_);
void add_RenewalOutcome_binding(nb::module_);
void add_RenewalRequest_binding(nb::module_);
void add_ValidationMessage_binding(nb::module_);
void add_ValidationResponse_binding(nb::module_);
void add_ValidationResults_binding(nb::module_);
void add_ZatcaClient_binding(nb::module_);
void add_ZatcaClientBuilder_binding(nb::module_);
void add_BindingError_binding(nb::module_);
void add_Bytes_binding(nb::module_);
void add_BytesList_binding(nb::module_);
void add_Certificate_binding(nb::module_);
void add_Config_binding(nb::module_);
void add_Csr_binding(nb::module_);
void add_CsrProperties_binding(nb::module_);
void add_InvoiceSigner_binding(nb::module_);
void add_PendingCsrSignature_binding(nb::module_);
void add_PendingInvoiceSignature_binding(nb::module_);
void add_PendingXmlSignature_binding(nb::module_);
void add_PublicKey_binding(nb::module_);
void add_SigningKey_binding(nb::module_);
void add_Address_binding(nb::module_);
void add_Adjustment_binding(nb::module_);
void add_AllowanceCharge_binding(nb::module_);
void add_ChainPosition_binding(nb::module_);
void add_FinalizedInvoice_binding(nb::module_);
void add_InvoiceBuilder_binding(nb::module_);
void add_InvoiceData_binding(nb::module_);
void add_InvoiceLineItem_binding(nb::module_);
void add_InvoiceNote_binding(nb::module_);
void add_InvoiceTotals_binding(nb::module_);
void add_LineItemBuilder_binding(nb::module_);
void add_OriginalInvoiceRef_binding(nb::module_);
void add_OtherId_binding(nb::module_);
void add_Party_binding(nb::module_);
void add_PaymentMeans_binding(nb::module_);
void add_SignedInvoice_binding(nb::module_);
void add_TaxExemption_binding(nb::module_);
void add_VatBreakdown_binding(nb::module_);
void add_VatId_binding(nb::module_);
void add_Xml_binding(nb::module_);
void add_IssuanceReport_binding(nb::module_);
void add_LocallyValidatedInvoice_binding(nb::module_);
void add_ZatcaFinding_binding(nb::module_);
void add_ZatcaRuleSource_binding(nb::module_);
void add_ZatcaStageReport_binding(nb::module_);
void add_ZatcaValidationReport_binding(nb::module_);
void add_ClearanceStatus_binding(nb::module_);
void add_InvoiceOperation_binding(nb::module_);
void add_InvoiceOutcome_binding(nb::module_);
void add_MessageType_binding(nb::module_);
void add_ReportingStatus_binding(nb::module_);
void add_ValidationStatus_binding(nb::module_);
void add_Environment_binding(nb::module_);
void add_AdjustmentKind_binding(nb::module_);
void add_InvoiceFlag_binding(nb::module_);
void add_InvoiceSubType_binding(nb::module_);
void add_InvoiceTypeKind_binding(nb::module_);
void add_VatCategory_binding(nb::module_);
void add_IssuanceOutcome_binding(nb::module_);
void add_Severity_binding(nb::module_);
void add_ValidationLayer_binding(nb::module_);
void add_ValidationLocationKind_binding(nb::module_);
void add_ZatcaStage_binding(nb::module_);
void add_ZatcaStageStatus_binding(nb::module_);
}

// Nanobind does not usually support custom deleters, so we're shimming some of the machinery to add that ability.
// On module init, the dummy type will have the normal nanobind inst_dealloc function in the tp_dealloc slot, so we
// pull it out, store it here, and then call it in the tp_dealloc function we are shimming in to all our types.
// Our custom tp_dealloc function will call the tp_free function instead of `delete`, allowing us effectively to override
// the delete operator.
// See https://nanobind.readthedocs.io/en/latest/lowlevel.html#customizing-type-creation and
// https://github.com/wjakob/nanobind/discussions/932
void (*nb_tp_dealloc)(void *) = nullptr;

void diplomat_tp_dealloc(PyObject *self)
{
    using namespace nb::detail;
    PyTypeObject *tp = Py_TYPE(self);
    const type_data *t = nb_type_data(tp);

    nb_inst *inst = (nb_inst *)self;
    void *p = inst_ptr(inst);
    if (inst->destruct)
    {
        inst->destruct = false;
        check(t->flags & (uint32_t)type_flags::is_destructible,
              "nanobind::detail::inst_dealloc(\"%s\"): attempted to call "
              "the destructor of a non-destructible type!",
              t->name);
        if (t->flags & (uint32_t)type_flags::has_destruct)
            t->destruct(p);
    }
    if (inst->cpp_delete)
    {
        inst->cpp_delete = false;
        auto tp_free = (freefunc)(PyType_GetSlot(tp, Py_tp_free));
        (*tp_free)(p);
    }
    (*nb_tp_dealloc)(self);
}

struct _Dummy {};

NB_MODULE(_native, mod)
{
    using namespace _native;

    {
        nb::class_<_Dummy> dummy(mod, "__dummy__");
        nb_tp_dealloc = (void (*)(void *))nb::type_get_slot(dummy, Py_tp_dealloc);
    }

    nb::class_<std::monostate>(mod, "monostate")
        .def("__repr__", [](const std::monostate &)
             { return ""; })
        .def("__str__", [](const std::monostate &)
             { return ""; });// Module declarations
    // Add bindings
    add_ClearedInvoice_binding(mod);
    add_ComplianceCsid_binding(mod);
    add_ComplianceRequest_binding(mod);
    add_HttpResponse_binding(mod);
    add_InvoiceRequest_binding(mod);
    add_ProductionCsid_binding(mod);
    add_ProductionRequest_binding(mod);
    add_RenewalOutcome_binding(mod);
    add_RenewalRequest_binding(mod);
    add_ValidationMessage_binding(mod);
    add_ValidationResponse_binding(mod);
    add_ValidationResults_binding(mod);
    add_ZatcaClient_binding(mod);
    add_ZatcaClientBuilder_binding(mod);
    add_BindingError_binding(mod);
    add_Bytes_binding(mod);
    add_BytesList_binding(mod);
    add_Certificate_binding(mod);
    add_Config_binding(mod);
    add_Csr_binding(mod);
    add_CsrProperties_binding(mod);
    add_InvoiceSigner_binding(mod);
    add_PendingCsrSignature_binding(mod);
    add_PendingInvoiceSignature_binding(mod);
    add_PendingXmlSignature_binding(mod);
    add_PublicKey_binding(mod);
    add_SigningKey_binding(mod);
    add_Address_binding(mod);
    add_Adjustment_binding(mod);
    add_AllowanceCharge_binding(mod);
    add_ChainPosition_binding(mod);
    add_FinalizedInvoice_binding(mod);
    add_InvoiceBuilder_binding(mod);
    add_InvoiceData_binding(mod);
    add_InvoiceLineItem_binding(mod);
    add_InvoiceNote_binding(mod);
    add_InvoiceTotals_binding(mod);
    add_LineItemBuilder_binding(mod);
    add_OriginalInvoiceRef_binding(mod);
    add_OtherId_binding(mod);
    add_Party_binding(mod);
    add_PaymentMeans_binding(mod);
    add_SignedInvoice_binding(mod);
    add_TaxExemption_binding(mod);
    add_VatBreakdown_binding(mod);
    add_VatId_binding(mod);
    add_Xml_binding(mod);
    add_IssuanceReport_binding(mod);
    add_LocallyValidatedInvoice_binding(mod);
    add_ZatcaFinding_binding(mod);
    add_ZatcaRuleSource_binding(mod);
    add_ZatcaStageReport_binding(mod);
    add_ZatcaValidationReport_binding(mod);
    add_ClearanceStatus_binding(mod);
    add_InvoiceOperation_binding(mod);
    add_InvoiceOutcome_binding(mod);
    add_MessageType_binding(mod);
    add_ReportingStatus_binding(mod);
    add_ValidationStatus_binding(mod);
    add_Environment_binding(mod);
    add_AdjustmentKind_binding(mod);
    add_InvoiceFlag_binding(mod);
    add_InvoiceSubType_binding(mod);
    add_InvoiceTypeKind_binding(mod);
    add_VatCategory_binding(mod);
    add_IssuanceOutcome_binding(mod);
    add_Severity_binding(mod);
    add_ValidationLayer_binding(mod);
    add_ValidationLocationKind_binding(mod);
    add_ZatcaStage_binding(mod);
    add_ZatcaStageStatus_binding(mod);
    
    
}