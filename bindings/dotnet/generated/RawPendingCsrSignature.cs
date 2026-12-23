using System;
using System.Runtime.InteropServices;
using Fatoora;
using Fatoora.Diplomat;

namespace Fatoora.Raw;

[StructLayout(LayoutKind.Sequential)]
internal partial struct PendingCsrSignature
{

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_PendingCsrSignature_prehash_copy", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatOwnedSliceU8 Prehash(PendingCsrSignature* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_PendingCsrSignature_finish_der", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultCsrBindingError FinishDer(PendingCsrSignature* handle, DiplomatSliceU8 signature);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_PendingCsrSignature_finish_raw", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultCsrBindingError FinishRaw(PendingCsrSignature* handle, DiplomatSliceU8 signature);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_PendingCsrSignature_destroy", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern void Destroy(PendingCsrSignature* handle);
}