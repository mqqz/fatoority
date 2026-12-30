using System;
using System.Runtime.InteropServices;
using Fatoora;
using Fatoora.Diplomat;

namespace Fatoora.Raw;

[StructLayout(LayoutKind.Sequential)]
internal partial struct ZatcaClientBuilder
{

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ZatcaClientBuilder_new", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern ZatcaClientBuilder* New(Config* config);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ZatcaClientBuilder_set_timeout", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError SetTimeout(ZatcaClientBuilder* handle, uint timeoutMs);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ZatcaClientBuilder_set_connect_timeout", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError SetConnectTimeout(ZatcaClientBuilder* handle, uint timeoutMs);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ZatcaClientBuilder_set_max_response_bytes", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError SetMaxResponseBytes(ZatcaClientBuilder* handle, uint bytes);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ZatcaClientBuilder_set_endpoint", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError SetEndpoint(ZatcaClientBuilder* handle, DiplomatSliceU8 url);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ZatcaClientBuilder_set_proxy", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError SetProxy(ZatcaClientBuilder* handle, DiplomatSliceU8 url);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ZatcaClientBuilder_disable_proxy", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError DisableProxy(ZatcaClientBuilder* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ZatcaClientBuilder_disable_sandbox_clearance", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError DisableSandboxClearance(ZatcaClientBuilder* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ZatcaClientBuilder_build", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultZatcaClientBindingError Build(ZatcaClientBuilder* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_ZatcaClientBuilder_destroy", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern void Destroy(ZatcaClientBuilder* handle);
}