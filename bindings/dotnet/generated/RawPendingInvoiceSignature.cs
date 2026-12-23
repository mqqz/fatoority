using System;
using System.Runtime.InteropServices;
using Fatoora;
using Fatoora.Diplomat;

namespace Fatoora.Raw;

[StructLayout(LayoutKind.Sequential)]
internal partial struct PendingInvoiceSignature
{

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_PendingInvoiceSignature_prehash_copy", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatOwnedSliceU8 Prehash(PendingInvoiceSignature* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_PendingInvoiceSignature_finish_der", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultSignedInvoiceBindingError FinishDer(PendingInvoiceSignature* handle, DiplomatSliceU8 signature);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_PendingInvoiceSignature_finish_raw", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultSignedInvoiceBindingError FinishRaw(PendingInvoiceSignature* handle, DiplomatSliceU8 signature);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_PendingInvoiceSignature_destroy", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern void Destroy(PendingInvoiceSignature* handle);
}