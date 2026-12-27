using System;
using System.Runtime.InteropServices;
using Fatoora;
using Fatoora.Diplomat;

namespace Fatoora.Raw;

[StructLayout(LayoutKind.Sequential)]
internal partial struct VatBreakdown
{

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_VatBreakdown_to_json", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError ToJson(VatBreakdown* handle, DiplomatWrite* writeable);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_VatBreakdown_from_json", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVatBreakdownBindingError FromJson(DiplomatSliceU8 json);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_VatBreakdown_has_vat_rate", CallingConvention = CallingConvention.Cdecl)]
    [return: MarshalAs(UnmanagedType.U1)]
    internal static unsafe extern bool HasVatRate(VatBreakdown* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_VatBreakdown_omit_vat_rate", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVatBreakdownBindingError OmitVatRate(VatBreakdown* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_VatBreakdown_new", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVatBreakdownBindingError New(VatCategory category, DiplomatSliceU8 rate, DiplomatSliceU8 taxableAmount, DiplomatSliceU8 taxAmount, TaxExemption* exemption);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_VatBreakdown_category", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern VatCategory Category(VatBreakdown* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_VatBreakdown_rate", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError Rate(VatBreakdown* handle, DiplomatWrite* writeable);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_VatBreakdown_taxable_amount", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError TaxableAmount(VatBreakdown* handle, DiplomatWrite* writeable);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_VatBreakdown_tax_amount", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError TaxAmount(VatBreakdown* handle, DiplomatWrite* writeable);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_VatBreakdown_exemption", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultTaxExemptionBindingError Exemption(VatBreakdown* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_VatBreakdown_destroy", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern void Destroy(VatBreakdown* handle);
}