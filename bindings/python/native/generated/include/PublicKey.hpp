#ifndef _NATIVE_PublicKey_HPP
#define _NATIVE_PublicKey_HPP

#include "PublicKey.d.hpp"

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

    typedef struct fatoora_PublicKey_from_spki_der_result {union {_native::capi::PublicKey* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_PublicKey_from_spki_der_result;
    fatoora_PublicKey_from_spki_der_result fatoora_PublicKey_from_spki_der(_native::diplomat::capi::DiplomatU8View der);

    typedef struct fatoora_PublicKey_from_spki_pem_result {union {_native::capi::PublicKey* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_PublicKey_from_spki_pem_result;
    fatoora_PublicKey_from_spki_pem_result fatoora_PublicKey_from_spki_pem(_native::diplomat::capi::DiplomatStringView pem);

    typedef struct fatoora_PublicKey_from_sec1_result {union {_native::capi::PublicKey* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_PublicKey_from_sec1_result;
    fatoora_PublicKey_from_sec1_result fatoora_PublicKey_from_sec1(_native::diplomat::capi::DiplomatU8View point);

    _native::capi::Bytes* fatoora_PublicKey_to_spki_der(const _native::capi::PublicKey* self);

    typedef struct fatoora_PublicKey_to_spki_pem_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_PublicKey_to_spki_pem_result;
    fatoora_PublicKey_to_spki_pem_result fatoora_PublicKey_to_spki_pem(const _native::capi::PublicKey* self, _native::diplomat::capi::DiplomatWrite* write);

    _native::capi::Bytes* fatoora_PublicKey_to_sec1(const _native::capi::PublicKey* self);

    void fatoora_PublicKey_destroy(PublicKey* self);

    } // extern "C"
} // namespace capi
} // namespace

inline _native::diplomat::result<std::unique_ptr<_native::PublicKey>, std::unique_ptr<_native::BindingError>> _native::PublicKey::from_spki_der(_native::diplomat::span<const uint8_t> der) {
    auto result = _native::capi::fatoora_PublicKey_from_spki_der({der.data(), der.size()});
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::PublicKey>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::PublicKey>>(std::unique_ptr<_native::PublicKey>(_native::PublicKey::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::PublicKey>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::unique_ptr<_native::PublicKey>, std::unique_ptr<_native::BindingError>> _native::PublicKey::from_spki_pem(std::string_view pem) {
    auto result = _native::capi::fatoora_PublicKey_from_spki_pem({pem.data(), pem.size()});
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::PublicKey>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::PublicKey>>(std::unique_ptr<_native::PublicKey>(_native::PublicKey::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::PublicKey>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::unique_ptr<_native::PublicKey>, std::unique_ptr<_native::BindingError>> _native::PublicKey::from_sec1(_native::diplomat::span<const uint8_t> point) {
    auto result = _native::capi::fatoora_PublicKey_from_sec1({point.data(), point.size()});
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::PublicKey>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::PublicKey>>(std::unique_ptr<_native::PublicKey>(_native::PublicKey::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::PublicKey>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline std::unique_ptr<_native::Bytes> _native::PublicKey::to_spki_der() const {
    auto result = _native::capi::fatoora_PublicKey_to_spki_der(this->AsFFI());
    return std::unique_ptr<_native::Bytes>(_native::Bytes::FromFFI(result));
}

inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> _native::PublicKey::to_spki_pem() const {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_PublicKey_to_spki_pem(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::string>(std::move(output))) : _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}
template<typename W>
inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::PublicKey::to_spki_pem_write(W& writeable) const {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_PublicKey_to_spki_pem(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline std::unique_ptr<_native::Bytes> _native::PublicKey::to_sec1() const {
    auto result = _native::capi::fatoora_PublicKey_to_sec1(this->AsFFI());
    return std::unique_ptr<_native::Bytes>(_native::Bytes::FromFFI(result));
}

inline const _native::capi::PublicKey* _native::PublicKey::AsFFI() const {
    return reinterpret_cast<const _native::capi::PublicKey*>(this);
}

inline _native::capi::PublicKey* _native::PublicKey::AsFFI() {
    return reinterpret_cast<_native::capi::PublicKey*>(this);
}

inline const _native::PublicKey* _native::PublicKey::FromFFI(const _native::capi::PublicKey* ptr) {
    return reinterpret_cast<const _native::PublicKey*>(ptr);
}

inline _native::PublicKey* _native::PublicKey::FromFFI(_native::capi::PublicKey* ptr) {
    return reinterpret_cast<_native::PublicKey*>(ptr);
}

inline void _native::PublicKey::operator delete(void* ptr) {
    _native::capi::fatoora_PublicKey_destroy(reinterpret_cast<_native::capi::PublicKey*>(ptr));
}


#endif // _NATIVE_PublicKey_HPP
