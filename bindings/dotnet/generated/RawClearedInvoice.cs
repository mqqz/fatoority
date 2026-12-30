using System;
using System.Runtime.InteropServices;
using Fatoora;
using Fatoora.Diplomat;

namespace Fatoora.Raw;

[StructLayout(LayoutKind.Sequential)]
internal partial struct ClearedInvoice
{

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ClearedInvoice_xml", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError Xml(ClearedInvoice* handle, DiplomatWrite* writeable);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ClearedInvoice_uuid", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError Uuid(ClearedInvoice* handle, DiplomatWrite* writeable);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ClearedInvoice_invoice_hash", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError InvoiceHash(ClearedInvoice* handle, DiplomatWrite* writeable);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ClearedInvoice_qr_code", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError QrCode(ClearedInvoice* handle, DiplomatWrite* writeable);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ClearedInvoice_verify_signature", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError VerifySignature(ClearedInvoice* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ClearedInvoice_signer_certificate", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultCertificateBindingError SignerCertificate(ClearedInvoice* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ClearedInvoice_destroy", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern void Destroy(ClearedInvoice* handle);
}