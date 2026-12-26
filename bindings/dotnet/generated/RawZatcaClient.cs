using System;
using System.Runtime.InteropServices;
using Fatoora;
using Fatoora.Diplomat;

namespace Fatoora.Raw;

[StructLayout(LayoutKind.Sequential)]
internal partial struct ZatcaClient
{

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ZatcaClient_new", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultZatcaClientBindingError New(Config* config);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ZatcaClient_with_timeout", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultZatcaClientBindingError WithTimeout(Config* config, uint timeoutMs);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ZatcaClient_request_compliance_csid", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultComplianceCsidBindingError RequestComplianceCsid(ZatcaClient* handle, Csr* csr, DiplomatSliceU8 otp);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ZatcaClient_request_production_csid", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultProductionCsidBindingError RequestProductionCsid(ZatcaClient* handle, ComplianceCsid* credentials);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ZatcaClient_renew_csid", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultRenewalOutcomeBindingError RenewCsid(ZatcaClient* handle, ProductionCsid* credentials, Csr* csr, DiplomatSliceU8 otp, DiplomatOptionSliceU8 acceptLanguage);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ZatcaClient_check_invoice_compliance", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultValidationResponseBindingError CheckInvoiceCompliance(ZatcaClient* handle, SignedInvoice* invoice, ComplianceCsid* credentials);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ZatcaClient_report_simplified_invoice", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultValidationResponseBindingError ReportSimplifiedInvoice(ZatcaClient* handle, SignedInvoice* invoice, ProductionCsid* credentials, ClearanceMode clearanceMode, DiplomatOptionSliceU8 acceptLanguage);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ZatcaClient_clear_standard_invoice", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultValidationResponseBindingError ClearStandardInvoice(ZatcaClient* handle, SignedInvoice* invoice, ProductionCsid* credentials, ClearanceMode clearanceMode, DiplomatOptionSliceU8 acceptLanguage);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ZatcaClient_report_standard_invoice", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultValidationResponseBindingError ReportStandardInvoice(ZatcaClient* handle, SignedInvoice* invoice, ProductionCsid* credentials, DiplomatOptionSliceU8 acceptLanguage);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ZatcaClient_send_invoice_request", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultZatcaHttpResponseBindingError SendInvoiceRequest(ZatcaClient* handle, InvoiceRequest* request);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ZatcaClient_send_compliance_request", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultZatcaHttpResponseBindingError SendComplianceRequest(ZatcaClient* handle, ComplianceRequest* request);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ZatcaClient_send_production_request", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultZatcaHttpResponseBindingError SendProductionRequest(ZatcaClient* handle, ProductionRequest* request);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ZatcaClient_send_renewal_request", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultZatcaHttpResponseBindingError SendRenewalRequest(ZatcaClient* handle, RenewalRequest* request);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ZatcaClient_prepare_request_compliance_csid", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultComplianceRequestBindingError PrepareRequestComplianceCsid(ZatcaClient* handle, Csr* csr, DiplomatSliceU8 otp);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ZatcaClient_prepare_request_production_csid", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultProductionRequestBindingError PrepareRequestProductionCsid(ZatcaClient* handle, ComplianceCsid* credentials);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ZatcaClient_prepare_renew_csid", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultRenewalRequestBindingError PrepareRenewCsid(ZatcaClient* handle, ProductionCsid* credentials, Csr* csr, DiplomatSliceU8 otp, DiplomatOptionSliceU8 acceptLanguage);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ZatcaClient_prepare_check_invoice_compliance", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultInvoiceRequestBindingError PrepareCheckInvoiceCompliance(ZatcaClient* handle, SignedInvoice* invoice, ComplianceCsid* credentials);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ZatcaClient_prepare_report_simplified_invoice", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultInvoiceRequestBindingError PrepareReportSimplifiedInvoice(ZatcaClient* handle, SignedInvoice* invoice, ProductionCsid* credentials, ClearanceMode clearanceMode, DiplomatOptionSliceU8 acceptLanguage);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ZatcaClient_prepare_clear_standard_invoice", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultInvoiceRequestBindingError PrepareClearStandardInvoice(ZatcaClient* handle, SignedInvoice* invoice, ProductionCsid* credentials, ClearanceMode clearanceMode, DiplomatOptionSliceU8 acceptLanguage);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ZatcaClient_prepare_report_standard_invoice", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultInvoiceRequestBindingError PrepareReportStandardInvoice(ZatcaClient* handle, SignedInvoice* invoice, ProductionCsid* credentials, DiplomatOptionSliceU8 acceptLanguage);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ZatcaClient_destroy", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern void Destroy(ZatcaClient* handle);
}