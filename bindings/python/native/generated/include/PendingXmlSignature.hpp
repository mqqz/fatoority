#ifndef _NATIVE_PendingXmlSignature_HPP
#define _NATIVE_PendingXmlSignature_HPP

#include "PendingXmlSignature.d.hpp"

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
#include "diplomat_runtime.hpp"


namespace _native {
namespace capi {
    extern "C" {

    _native::capi::Bytes* fatoora_PendingXmlSignature_prehash_bytes(const _native::capi::PendingXmlSignature* self);

    typedef struct fatoora_PendingXmlSignature_finish_der_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_PendingXmlSignature_finish_der_result;
    fatoora_PendingXmlSignature_finish_der_result fatoora_PendingXmlSignature_finish_der(_native::capi::PendingXmlSignature* self, _native::diplomat::capi::DiplomatU8View signature, _native::diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_PendingXmlSignature_finish_raw_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_PendingXmlSignature_finish_raw_result;
    fatoora_PendingXmlSignature_finish_raw_result fatoora_PendingXmlSignature_finish_raw(_native::capi::PendingXmlSignature* self, _native::diplomat::capi::DiplomatU8View signature, _native::diplomat::capi::DiplomatWrite* write);

    void fatoora_PendingXmlSignature_destroy(PendingXmlSignature* self);

    } // extern "C"
} // namespace capi
} // namespace

inline std::unique_ptr<_native::Bytes> _native::PendingXmlSignature::prehash_bytes() const {
    auto result = _native::capi::fatoora_PendingXmlSignature_prehash_bytes(this->AsFFI());
    return std::unique_ptr<_native::Bytes>(_native::Bytes::FromFFI(result));
}

inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> _native::PendingXmlSignature::finish_der(_native::diplomat::span<const uint8_t> signature) {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_PendingXmlSignature_finish_der(this->AsFFI(),
        {signature.data(), signature.size()},
        &write);
    return result.is_ok ? _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::string>(std::move(output))) : _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}
template<typename W>
inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::PendingXmlSignature::finish_der_write(_native::diplomat::span<const uint8_t> signature, W& writeable) {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_PendingXmlSignature_finish_der(this->AsFFI(),
        {signature.data(), signature.size()},
        &write);
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> _native::PendingXmlSignature::finish_raw(_native::diplomat::span<const uint8_t> signature) {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_PendingXmlSignature_finish_raw(this->AsFFI(),
        {signature.data(), signature.size()},
        &write);
    return result.is_ok ? _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::string>(std::move(output))) : _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}
template<typename W>
inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::PendingXmlSignature::finish_raw_write(_native::diplomat::span<const uint8_t> signature, W& writeable) {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_PendingXmlSignature_finish_raw(this->AsFFI(),
        {signature.data(), signature.size()},
        &write);
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline const _native::capi::PendingXmlSignature* _native::PendingXmlSignature::AsFFI() const {
    return reinterpret_cast<const _native::capi::PendingXmlSignature*>(this);
}

inline _native::capi::PendingXmlSignature* _native::PendingXmlSignature::AsFFI() {
    return reinterpret_cast<_native::capi::PendingXmlSignature*>(this);
}

inline const _native::PendingXmlSignature* _native::PendingXmlSignature::FromFFI(const _native::capi::PendingXmlSignature* ptr) {
    return reinterpret_cast<const _native::PendingXmlSignature*>(ptr);
}

inline _native::PendingXmlSignature* _native::PendingXmlSignature::FromFFI(_native::capi::PendingXmlSignature* ptr) {
    return reinterpret_cast<_native::PendingXmlSignature*>(ptr);
}

inline void _native::PendingXmlSignature::operator delete(void* ptr) {
    _native::capi::fatoora_PendingXmlSignature_destroy(reinterpret_cast<_native::capi::PendingXmlSignature*>(ptr));
}


#endif // _NATIVE_PendingXmlSignature_HPP
