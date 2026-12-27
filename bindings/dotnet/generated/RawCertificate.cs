using System;
using System.Runtime.InteropServices;
using Fatoora;
using Fatoora.Diplomat;

namespace Fatoora.Raw;

[StructLayout(LayoutKind.Sequential)]
internal partial struct Certificate
{

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_Certificate_from_pem", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultCertificateBindingError FromPem(DiplomatSliceU8 pem);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_Certificate_from_der", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultCertificateBindingError FromDer(DiplomatSliceU8 der);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_Certificate_from_binary_security_token", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultCertificateBindingError FromBinarySecurityToken(DiplomatSliceU8 token);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_Certificate_to_der", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern Bytes* ToDer(Certificate* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_Certificate_to_pem", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError ToPem(Certificate* handle, DiplomatWrite* writeable);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_Certificate_subject", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError Subject(Certificate* handle, DiplomatWrite* writeable);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_Certificate_issuer", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError Issuer(Certificate* handle, DiplomatWrite* writeable);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_Certificate_serial_number", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError SerialNumber(Certificate* handle, DiplomatWrite* writeable);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_Certificate_not_before", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError NotBefore(Certificate* handle, DiplomatWrite* writeable);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_Certificate_not_after", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError NotAfter(Certificate* handle, DiplomatWrite* writeable);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_Certificate_vat_number", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatOptionVoid VatNumber(Certificate* handle, DiplomatWrite* writeable);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_Certificate_invoice_types", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatOptionVoid InvoiceTypes(Certificate* handle, DiplomatWrite* writeable);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_Certificate_permits_standard_invoices", CallingConvention = CallingConvention.Cdecl)]
    [return: MarshalAs(UnmanagedType.U1)]
    internal static unsafe extern bool PermitsStandardInvoices(Certificate* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_Certificate_permits_simplified_invoices", CallingConvention = CallingConvention.Cdecl)]
    [return: MarshalAs(UnmanagedType.U1)]
    internal static unsafe extern bool PermitsSimplifiedInvoices(Certificate* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_Certificate_public_key_spki_der", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern Bytes* PublicKeySpkiDer(Certificate* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_Certificate_public_key", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultPublicKeyBindingError PublicKey(Certificate* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_Certificate_destroy", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern void Destroy(Certificate* handle);
}