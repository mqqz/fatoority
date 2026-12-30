using System;
using System.Runtime.InteropServices;
using Fatoora;
using Fatoora.Diplomat;

namespace Fatoora.Raw;

[StructLayout(LayoutKind.Sequential)]
internal partial struct PublicKey
{

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_PublicKey_from_spki_der", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultPublicKeyBindingError FromSpkiDer(DiplomatSliceU8 der);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_PublicKey_from_spki_pem", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultPublicKeyBindingError FromSpkiPem(DiplomatSliceU8 pem);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_PublicKey_from_sec1", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultPublicKeyBindingError FromSec1(DiplomatSliceU8 point);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_PublicKey_to_spki_der", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern Bytes* ToSpkiDer(PublicKey* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_PublicKey_to_spki_pem", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern DiplomatResultVoidBindingError ToSpkiPem(PublicKey* handle, DiplomatWrite* writeable);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_PublicKey_to_sec1", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern Bytes* ToSec1(PublicKey* handle);

    [DllImport(DiplomatNativeLib.Name, EntryPoint = "fatoora_PublicKey_destroy", CallingConvention = CallingConvention.Cdecl)]
    internal static unsafe extern void Destroy(PublicKey* handle);
}