using System;
using System.Runtime.InteropServices;
using Fatoora;
using Fatoora.Diplomat;

namespace Fatoora.Raw;

[StructLayout(LayoutKind.Sequential)]
internal partial struct ChainPosition
{

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ChainPosition_first", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern ChainPosition* First();

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ChainPosition_after", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultChainPositionBindingError After(ulong previousCounter, DiplomatSliceU8 previousHash);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ChainPosition_after_invoice", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultChainPositionBindingError AfterInvoice(SignedInvoice* previous);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ChainPosition_invoice_counter", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern ulong InvoiceCounter(ChainPosition* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ChainPosition_previous_invoice_hash", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError PreviousInvoiceHash(ChainPosition* handle, DiplomatWrite* writeable);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ChainPosition_check_finalized", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError CheckFinalized(ChainPosition* handle, FinalizedInvoice* invoice);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ChainPosition_check_signed", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError CheckSigned(ChainPosition* handle, SignedInvoice* invoice);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ChainPosition_destroy", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern void Destroy(ChainPosition* handle);
}