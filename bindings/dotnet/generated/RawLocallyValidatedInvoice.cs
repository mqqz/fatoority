using System;
using System.Runtime.InteropServices;
using Fatoora;
using Fatoora.Diplomat;

namespace Fatoora.Raw;

[StructLayout(LayoutKind.Sequential)]
internal partial struct LocallyValidatedInvoice
{

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_LocallyValidatedInvoice_invoice", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern SignedInvoice* Invoice(LocallyValidatedInvoice* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_LocallyValidatedInvoice_report", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern ZatcaValidationReport* Report(LocallyValidatedInvoice* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_LocallyValidatedInvoice_warnings_len", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern nuint WarningsLen(LocallyValidatedInvoice* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_LocallyValidatedInvoice_warning", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultZatcaFindingBindingError Warning(LocallyValidatedInvoice* handle, nuint index);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_LocallyValidatedInvoice_destroy", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern void Destroy(LocallyValidatedInvoice* handle);
}