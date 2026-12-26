using System;
using System.Runtime.InteropServices;
using Fatoora;
using Fatoora.Diplomat;

namespace Fatoora.Raw;

[StructLayout(LayoutKind.Sequential)]
internal partial struct RenewalOutcome
{

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_RenewalOutcome_decode_response", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultRenewalOutcomeBindingError DecodeResponse(ZatcaEnvironment environment, ushort status, DiplomatSliceU8 body);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_RenewalOutcome_compliance_csid", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultComplianceCsidBindingError ComplianceCsid(RenewalOutcome* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_RenewalOutcome_production_csid", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultProductionCsidBindingError ProductionCsid(RenewalOutcome* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_RenewalOutcome_destroy", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern void Destroy(RenewalOutcome* handle);
}