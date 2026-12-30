#ifndef _NATIVE_Certificate_HPP
#define _NATIVE_Certificate_HPP

#include "Certificate.d.hpp"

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
#include "PublicKey.hpp"
#include "diplomat_runtime.hpp"


namespace _native {
namespace capi {
    extern "C" {

    typedef struct fatoora_Certificate_from_pem_result {union {_native::capi::Certificate* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_Certificate_from_pem_result;
    fatoora_Certificate_from_pem_result fatoora_Certificate_from_pem(_native::diplomat::capi::DiplomatStringView pem);

    typedef struct fatoora_Certificate_from_der_result {union {_native::capi::Certificate* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_Certificate_from_der_result;
    fatoora_Certificate_from_der_result fatoora_Certificate_from_der(_native::diplomat::capi::DiplomatU8View der);

    typedef struct fatoora_Certificate_from_binary_security_token_result {union {_native::capi::Certificate* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_Certificate_from_binary_security_token_result;
    fatoora_Certificate_from_binary_security_token_result fatoora_Certificate_from_binary_security_token(_native::diplomat::capi::DiplomatStringView token);

    _native::capi::Bytes* fatoora_Certificate_to_der(const _native::capi::Certificate* self);

    typedef struct fatoora_Certificate_to_pem_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_Certificate_to_pem_result;
    fatoora_Certificate_to_pem_result fatoora_Certificate_to_pem(const _native::capi::Certificate* self, _native::diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_Certificate_subject_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_Certificate_subject_result;
    fatoora_Certificate_subject_result fatoora_Certificate_subject(const _native::capi::Certificate* self, _native::diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_Certificate_issuer_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_Certificate_issuer_result;
    fatoora_Certificate_issuer_result fatoora_Certificate_issuer(const _native::capi::Certificate* self, _native::diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_Certificate_serial_number_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_Certificate_serial_number_result;
    fatoora_Certificate_serial_number_result fatoora_Certificate_serial_number(const _native::capi::Certificate* self, _native::diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_Certificate_not_before_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_Certificate_not_before_result;
    fatoora_Certificate_not_before_result fatoora_Certificate_not_before(const _native::capi::Certificate* self, _native::diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_Certificate_not_after_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_Certificate_not_after_result;
    fatoora_Certificate_not_after_result fatoora_Certificate_not_after(const _native::capi::Certificate* self, _native::diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_Certificate_vat_number_result { bool is_ok;} fatoora_Certificate_vat_number_result;
    fatoora_Certificate_vat_number_result fatoora_Certificate_vat_number(const _native::capi::Certificate* self, _native::diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_Certificate_invoice_types_result { bool is_ok;} fatoora_Certificate_invoice_types_result;
    fatoora_Certificate_invoice_types_result fatoora_Certificate_invoice_types(const _native::capi::Certificate* self, _native::diplomat::capi::DiplomatWrite* write);

    bool fatoora_Certificate_permits_standard_invoices(const _native::capi::Certificate* self);

    bool fatoora_Certificate_permits_simplified_invoices(const _native::capi::Certificate* self);

    _native::capi::Bytes* fatoora_Certificate_public_key_spki_der(const _native::capi::Certificate* self);

    typedef struct fatoora_Certificate_public_key_result {union {_native::capi::PublicKey* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_Certificate_public_key_result;
    fatoora_Certificate_public_key_result fatoora_Certificate_public_key(const _native::capi::Certificate* self);

    void fatoora_Certificate_destroy(Certificate* self);

    } // extern "C"
} // namespace capi
} // namespace

inline _native::diplomat::result<std::unique_ptr<_native::Certificate>, std::unique_ptr<_native::BindingError>> _native::Certificate::from_pem(std::string_view pem) {
    auto result = _native::capi::fatoora_Certificate_from_pem({pem.data(), pem.size()});
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::Certificate>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::Certificate>>(std::unique_ptr<_native::Certificate>(_native::Certificate::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::Certificate>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::unique_ptr<_native::Certificate>, std::unique_ptr<_native::BindingError>> _native::Certificate::from_der(_native::diplomat::span<const uint8_t> der) {
    auto result = _native::capi::fatoora_Certificate_from_der({der.data(), der.size()});
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::Certificate>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::Certificate>>(std::unique_ptr<_native::Certificate>(_native::Certificate::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::Certificate>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::unique_ptr<_native::Certificate>, std::unique_ptr<_native::BindingError>> _native::Certificate::from_binary_security_token(std::string_view token) {
    auto result = _native::capi::fatoora_Certificate_from_binary_security_token({token.data(), token.size()});
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::Certificate>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::Certificate>>(std::unique_ptr<_native::Certificate>(_native::Certificate::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::Certificate>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline std::unique_ptr<_native::Bytes> _native::Certificate::to_der() const {
    auto result = _native::capi::fatoora_Certificate_to_der(this->AsFFI());
    return std::unique_ptr<_native::Bytes>(_native::Bytes::FromFFI(result));
}

inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> _native::Certificate::to_pem() const {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_Certificate_to_pem(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::string>(std::move(output))) : _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}
template<typename W>
inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::Certificate::to_pem_write(W& writeable) const {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_Certificate_to_pem(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> _native::Certificate::subject() const {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_Certificate_subject(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::string>(std::move(output))) : _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}
template<typename W>
inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::Certificate::subject_write(W& writeable) const {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_Certificate_subject(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> _native::Certificate::issuer() const {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_Certificate_issuer(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::string>(std::move(output))) : _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}
template<typename W>
inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::Certificate::issuer_write(W& writeable) const {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_Certificate_issuer(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> _native::Certificate::serial_number() const {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_Certificate_serial_number(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::string>(std::move(output))) : _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}
template<typename W>
inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::Certificate::serial_number_write(W& writeable) const {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_Certificate_serial_number(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> _native::Certificate::not_before() const {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_Certificate_not_before(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::string>(std::move(output))) : _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}
template<typename W>
inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::Certificate::not_before_write(W& writeable) const {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_Certificate_not_before(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> _native::Certificate::not_after() const {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_Certificate_not_after(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::string>(std::move(output))) : _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}
template<typename W>
inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::Certificate::not_after_write(W& writeable) const {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_Certificate_not_after(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline std::optional<std::string> _native::Certificate::vat_number() const {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_Certificate_vat_number(this->AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> _native::Certificate::vat_number_write(W& writeable) const {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_Certificate_vat_number(this->AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>(std::monostate()) : std::nullopt;
}

inline std::optional<std::string> _native::Certificate::invoice_types() const {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_Certificate_invoice_types(this->AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> _native::Certificate::invoice_types_write(W& writeable) const {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_Certificate_invoice_types(this->AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>(std::monostate()) : std::nullopt;
}

inline bool _native::Certificate::permits_standard_invoices() const {
    auto result = _native::capi::fatoora_Certificate_permits_standard_invoices(this->AsFFI());
    return result;
}

inline bool _native::Certificate::permits_simplified_invoices() const {
    auto result = _native::capi::fatoora_Certificate_permits_simplified_invoices(this->AsFFI());
    return result;
}

inline std::unique_ptr<_native::Bytes> _native::Certificate::public_key_spki_der() const {
    auto result = _native::capi::fatoora_Certificate_public_key_spki_der(this->AsFFI());
    return std::unique_ptr<_native::Bytes>(_native::Bytes::FromFFI(result));
}

inline _native::diplomat::result<std::unique_ptr<_native::PublicKey>, std::unique_ptr<_native::BindingError>> _native::Certificate::public_key() const {
    auto result = _native::capi::fatoora_Certificate_public_key(this->AsFFI());
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::PublicKey>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::PublicKey>>(std::unique_ptr<_native::PublicKey>(_native::PublicKey::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::PublicKey>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline const _native::capi::Certificate* _native::Certificate::AsFFI() const {
    return reinterpret_cast<const _native::capi::Certificate*>(this);
}

inline _native::capi::Certificate* _native::Certificate::AsFFI() {
    return reinterpret_cast<_native::capi::Certificate*>(this);
}

inline const _native::Certificate* _native::Certificate::FromFFI(const _native::capi::Certificate* ptr) {
    return reinterpret_cast<const _native::Certificate*>(ptr);
}

inline _native::Certificate* _native::Certificate::FromFFI(_native::capi::Certificate* ptr) {
    return reinterpret_cast<_native::Certificate*>(ptr);
}

inline void _native::Certificate::operator delete(void* ptr) {
    _native::capi::fatoora_Certificate_destroy(reinterpret_cast<_native::capi::Certificate*>(ptr));
}


#endif // _NATIVE_Certificate_HPP
