#ifndef _NATIVE_ClearedInvoice_HPP
#define _NATIVE_ClearedInvoice_HPP

#include "ClearedInvoice.d.hpp"

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <memory>
#include <functional>
#include <optional>
#include <cstdlib>
#include "BindingError.hpp"
#include "Certificate.hpp"
#include "diplomat_runtime.hpp"


namespace _native {
namespace capi {
    extern "C" {

    typedef struct fatoora_ClearedInvoice_xml_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_ClearedInvoice_xml_result;
    fatoora_ClearedInvoice_xml_result fatoora_ClearedInvoice_xml(const _native::capi::ClearedInvoice* self, _native::diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_ClearedInvoice_uuid_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_ClearedInvoice_uuid_result;
    fatoora_ClearedInvoice_uuid_result fatoora_ClearedInvoice_uuid(const _native::capi::ClearedInvoice* self, _native::diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_ClearedInvoice_invoice_hash_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_ClearedInvoice_invoice_hash_result;
    fatoora_ClearedInvoice_invoice_hash_result fatoora_ClearedInvoice_invoice_hash(const _native::capi::ClearedInvoice* self, _native::diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_ClearedInvoice_qr_code_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_ClearedInvoice_qr_code_result;
    fatoora_ClearedInvoice_qr_code_result fatoora_ClearedInvoice_qr_code(const _native::capi::ClearedInvoice* self, _native::diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_ClearedInvoice_verify_signature_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_ClearedInvoice_verify_signature_result;
    fatoora_ClearedInvoice_verify_signature_result fatoora_ClearedInvoice_verify_signature(const _native::capi::ClearedInvoice* self);

    typedef struct fatoora_ClearedInvoice_signer_certificate_result {union {_native::capi::Certificate* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_ClearedInvoice_signer_certificate_result;
    fatoora_ClearedInvoice_signer_certificate_result fatoora_ClearedInvoice_signer_certificate(const _native::capi::ClearedInvoice* self);

    void fatoora_ClearedInvoice_destroy(ClearedInvoice* self);

    } // extern "C"
} // namespace capi
} // namespace

inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> _native::ClearedInvoice::xml() const {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_ClearedInvoice_xml(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::string>(std::move(output))) : _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}
template<typename W>
inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::ClearedInvoice::xml_write(W& writeable) const {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_ClearedInvoice_xml(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> _native::ClearedInvoice::uuid() const {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_ClearedInvoice_uuid(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::string>(std::move(output))) : _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}
template<typename W>
inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::ClearedInvoice::uuid_write(W& writeable) const {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_ClearedInvoice_uuid(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> _native::ClearedInvoice::invoice_hash() const {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_ClearedInvoice_invoice_hash(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::string>(std::move(output))) : _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}
template<typename W>
inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::ClearedInvoice::invoice_hash_write(W& writeable) const {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_ClearedInvoice_invoice_hash(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> _native::ClearedInvoice::qr_code() const {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_ClearedInvoice_qr_code(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::string>(std::move(output))) : _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}
template<typename W>
inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::ClearedInvoice::qr_code_write(W& writeable) const {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_ClearedInvoice_qr_code(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::ClearedInvoice::verify_signature() const {
    auto result = _native::capi::fatoora_ClearedInvoice_verify_signature(this->AsFFI());
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::unique_ptr<_native::Certificate>, std::unique_ptr<_native::BindingError>> _native::ClearedInvoice::signer_certificate() const {
    auto result = _native::capi::fatoora_ClearedInvoice_signer_certificate(this->AsFFI());
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::Certificate>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::Certificate>>(std::unique_ptr<_native::Certificate>(_native::Certificate::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::Certificate>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline const _native::capi::ClearedInvoice* _native::ClearedInvoice::AsFFI() const {
    return reinterpret_cast<const _native::capi::ClearedInvoice*>(this);
}

inline _native::capi::ClearedInvoice* _native::ClearedInvoice::AsFFI() {
    return reinterpret_cast<_native::capi::ClearedInvoice*>(this);
}

inline const _native::ClearedInvoice* _native::ClearedInvoice::FromFFI(const _native::capi::ClearedInvoice* ptr) {
    return reinterpret_cast<const _native::ClearedInvoice*>(ptr);
}

inline _native::ClearedInvoice* _native::ClearedInvoice::FromFFI(_native::capi::ClearedInvoice* ptr) {
    return reinterpret_cast<_native::ClearedInvoice*>(ptr);
}

inline void _native::ClearedInvoice::operator delete(void* ptr) {
    _native::capi::fatoora_ClearedInvoice_destroy(reinterpret_cast<_native::capi::ClearedInvoice*>(ptr));
}


#endif // _NATIVE_ClearedInvoice_HPP
