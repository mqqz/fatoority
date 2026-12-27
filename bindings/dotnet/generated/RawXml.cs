using System;
using System.Runtime.InteropServices;
using Fatoora;
using Fatoora.Diplomat;

namespace Fatoora.Raw;

[StructLayout(LayoutKind.Sequential)]
internal partial struct Xml
{

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_Xml_begin_signing", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultPendingXmlSignatureBindingError BeginSigning(DiplomatSliceU8 xml, Certificate* certificate);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_Xml_begin_signing_at", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultPendingXmlSignatureBindingError BeginSigningAt(DiplomatSliceU8 xml, Certificate* certificate, DiplomatSliceU8 signingTime);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_Xml_validate_zatca_with_previous_invoice_hash", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultZatcaValidationReportBindingError ValidateZatcaWithPreviousInvoiceHash(DiplomatSliceU8 xml, DiplomatOptionSliceU8 previousInvoiceHash, DiplomatOptionSliceU8 evaluatedAt);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_Xml_validate", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultBoolBindingError Validate(DiplomatSliceU8 xml);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_Xml_compute_invoice_hash", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError ComputeInvoiceHash(DiplomatSliceU8 xml, DiplomatWrite* writeable);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_Xml_hash", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError Hash(DiplomatSliceU8 xml, DiplomatWrite* writeable);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_Xml_destroy", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern void Destroy(Xml* handle);
}