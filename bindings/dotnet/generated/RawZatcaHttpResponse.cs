using System;
using System.Runtime.InteropServices;
using Fatoora;
using Fatoora.Diplomat;

namespace Fatoora.Raw;

[StructLayout(LayoutKind.Sequential)]
internal partial struct ZatcaHttpResponse
{

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_HttpResponse_new", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultZatcaHttpResponseBindingError New(ushort status, DiplomatSliceU8 body);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_HttpResponse_add_header", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError AddHeader(ZatcaHttpResponse* handle, DiplomatSliceU8 name, DiplomatSliceU8 value);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_HttpResponse_mark_incomplete", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError MarkIncomplete(ZatcaHttpResponse* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_HttpResponse_mark_too_large", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError MarkTooLarge(ZatcaHttpResponse* handle, uint limit);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_HttpResponse_status", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern ushort Status(ZatcaHttpResponse* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_HttpResponse_headers_json", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError HeadersJson(ZatcaHttpResponse* handle, DiplomatWrite* writeable);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_HttpResponse_header", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatOptionVoid Header(ZatcaHttpResponse* handle, DiplomatSliceU8 name, DiplomatWrite* writeable);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_HttpResponse_body", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultBytesBindingError Body(ZatcaHttpResponse* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_HttpResponse_is_complete", CallingConvention = CallingConvention.Cdecl)]
    [return: MarshalAs(UnmanagedType.U1)]
    internal static unsafe extern bool IsComplete(ZatcaHttpResponse* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_HttpResponse_exceeded_limit", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatOptionUInt ExceededLimit(ZatcaHttpResponse* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_HttpResponse_retry_after_seconds", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatOptionUInt RetryAfterSeconds(ZatcaHttpResponse* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_HttpResponse_destroy", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern void Destroy(ZatcaHttpResponse* handle);
}