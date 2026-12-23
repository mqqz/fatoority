using System;
using System.Runtime.InteropServices;
using Fatoora;
using Fatoora.Diplomat;

namespace Fatoora.Raw;

[StructLayout(LayoutKind.Sequential)]
internal partial struct PendingXmlSignature
{

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_PendingXmlSignature_prehash_copy", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatOwnedSliceU8 Prehash(PendingXmlSignature* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_PendingXmlSignature_finish_der", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError FinishDer(PendingXmlSignature* handle, DiplomatSliceU8 signature, DiplomatWrite* writeable);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_PendingXmlSignature_finish_raw", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError FinishRaw(PendingXmlSignature* handle, DiplomatSliceU8 signature, DiplomatWrite* writeable);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_PendingXmlSignature_destroy", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern void Destroy(PendingXmlSignature* handle);
}