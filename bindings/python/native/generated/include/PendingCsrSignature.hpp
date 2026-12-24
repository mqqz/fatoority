#ifndef _NATIVE_PendingCsrSignature_HPP
#define _NATIVE_PendingCsrSignature_HPP

#include "PendingCsrSignature.d.hpp"

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <memory>
#include <functional>
#include <optional>
#include <cstdlib>
#include "BindingError.hpp"
#include "Bytes.hpp"
#include "Csr.hpp"
#include "diplomat_runtime.hpp"


namespace _native {
namespace capi {
    extern "C" {

    _native::capi::Bytes* fatoora_PendingCsrSignature_prehash_bytes(const _native::capi::PendingCsrSignature* self);

    typedef struct fatoora_PendingCsrSignature_finish_der_result {union {_native::capi::Csr* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_PendingCsrSignature_finish_der_result;
    fatoora_PendingCsrSignature_finish_der_result fatoora_PendingCsrSignature_finish_der(_native::capi::PendingCsrSignature* self, _native::diplomat::capi::DiplomatU8View signature);

    typedef struct fatoora_PendingCsrSignature_finish_raw_result {union {_native::capi::Csr* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_PendingCsrSignature_finish_raw_result;
    fatoora_PendingCsrSignature_finish_raw_result fatoora_PendingCsrSignature_finish_raw(_native::capi::PendingCsrSignature* self, _native::diplomat::capi::DiplomatU8View signature);

    void fatoora_PendingCsrSignature_destroy(PendingCsrSignature* self);

    } // extern "C"
} // namespace capi
} // namespace

inline std::unique_ptr<_native::Bytes> _native::PendingCsrSignature::prehash_bytes() const {
    auto result = _native::capi::fatoora_PendingCsrSignature_prehash_bytes(this->AsFFI());
    return std::unique_ptr<_native::Bytes>(_native::Bytes::FromFFI(result));
}

inline _native::diplomat::result<std::unique_ptr<_native::Csr>, std::unique_ptr<_native::BindingError>> _native::PendingCsrSignature::finish_der(_native::diplomat::span<const uint8_t> signature) {
    auto result = _native::capi::fatoora_PendingCsrSignature_finish_der(this->AsFFI(),
        {signature.data(), signature.size()});
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::Csr>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::Csr>>(std::unique_ptr<_native::Csr>(_native::Csr::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::Csr>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::unique_ptr<_native::Csr>, std::unique_ptr<_native::BindingError>> _native::PendingCsrSignature::finish_raw(_native::diplomat::span<const uint8_t> signature) {
    auto result = _native::capi::fatoora_PendingCsrSignature_finish_raw(this->AsFFI(),
        {signature.data(), signature.size()});
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::Csr>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::Csr>>(std::unique_ptr<_native::Csr>(_native::Csr::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::Csr>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline const _native::capi::PendingCsrSignature* _native::PendingCsrSignature::AsFFI() const {
    return reinterpret_cast<const _native::capi::PendingCsrSignature*>(this);
}

inline _native::capi::PendingCsrSignature* _native::PendingCsrSignature::AsFFI() {
    return reinterpret_cast<_native::capi::PendingCsrSignature*>(this);
}

inline const _native::PendingCsrSignature* _native::PendingCsrSignature::FromFFI(const _native::capi::PendingCsrSignature* ptr) {
    return reinterpret_cast<const _native::PendingCsrSignature*>(ptr);
}

inline _native::PendingCsrSignature* _native::PendingCsrSignature::FromFFI(_native::capi::PendingCsrSignature* ptr) {
    return reinterpret_cast<_native::PendingCsrSignature*>(ptr);
}

inline void _native::PendingCsrSignature::operator delete(void* ptr) {
    _native::capi::fatoora_PendingCsrSignature_destroy(reinterpret_cast<_native::capi::PendingCsrSignature*>(ptr));
}


#endif // _NATIVE_PendingCsrSignature_HPP
