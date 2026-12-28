using System;
using System.Runtime.InteropServices;
using Fatoora;
using Fatoora.Diplomat;

namespace Fatoora.Raw;

[StructLayout(LayoutKind.Sequential)]
internal partial struct IssuanceReport
{

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_IssuanceReport_outcome", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern IssuanceOutcome Outcome(IssuanceReport* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_IssuanceReport_profile_report", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern ZatcaValidationReport* ProfileReport(IssuanceReport* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_IssuanceReport_additional_findings_len", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern nuint AdditionalFindingsLen(IssuanceReport* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_IssuanceReport_additional_finding", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultZatcaFindingBindingError AdditionalFinding(IssuanceReport* handle, nuint index);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_IssuanceReport_to_json", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError ToJson(IssuanceReport* handle, DiplomatWrite* writeable);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_IssuanceReport_destroy", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern void Destroy(IssuanceReport* handle);
}