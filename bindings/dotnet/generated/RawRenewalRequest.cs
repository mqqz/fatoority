using System;
using System.Runtime.InteropServices;
using Fatoora;
using Fatoora.Diplomat;

namespace Fatoora.Raw;

[StructLayout(LayoutKind.Sequential)]
internal partial struct RenewalRequest
{

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_RenewalRequest_method", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError Method(RenewalRequest* handle, DiplomatWrite* writeable);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_RenewalRequest_url", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError Url(RenewalRequest* handle, DiplomatWrite* writeable);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_RenewalRequest_headers_json", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError HeadersJson(RenewalRequest* handle, DiplomatWrite* writeable);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_RenewalRequest_body", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultBytesBindingError Body(RenewalRequest* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_RenewalRequest_env", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultZatcaEnvironmentBindingError Env(RenewalRequest* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_RenewalRequest_decode", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultRenewalOutcomeBindingError Decode(RenewalRequest* handle, ushort status, DiplomatSliceU8 body);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_RenewalRequest_decode_response", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultRenewalOutcomeBindingError DecodeResponse(RenewalRequest* handle, ZatcaHttpResponse* response);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_RenewalRequest_destroy", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern void Destroy(RenewalRequest* handle);
}