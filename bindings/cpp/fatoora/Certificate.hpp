#ifndef fatoora_Certificate_HPP
#define fatoora_Certificate_HPP

#include "Certificate.d.hpp"

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <memory>
#include <functional>
#include <optional>
#include <cstdlib>
#include "../diplomat_runtime.hpp"
#include "BindingError.hpp"
#include "Bytes.hpp"
#include "PublicKey.hpp"


namespace fatoora {
namespace capi {
    extern "C" {

    typedef struct fatoora_Certificate_from_pem_result {union {fatoora::capi::Certificate* ok; fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_Certificate_from_pem_result;
    fatoora_Certificate_from_pem_result fatoora_Certificate_from_pem(diplomat::capi::DiplomatStringView pem);

    typedef struct fatoora_Certificate_from_der_result {union {fatoora::capi::Certificate* ok; fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_Certificate_from_der_result;
    fatoora_Certificate_from_der_result fatoora_Certificate_from_der(diplomat::capi::DiplomatU8View der);

    typedef struct fatoora_Certificate_from_binary_security_token_result {union {fatoora::capi::Certificate* ok; fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_Certificate_from_binary_security_token_result;
    fatoora_Certificate_from_binary_security_token_result fatoora_Certificate_from_binary_security_token(diplomat::capi::DiplomatStringView token);

    fatoora::capi::Bytes* fatoora_Certificate_to_der(const fatoora::capi::Certificate* self);

    typedef struct fatoora_Certificate_to_pem_result {union { fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_Certificate_to_pem_result;
    fatoora_Certificate_to_pem_result fatoora_Certificate_to_pem(const fatoora::capi::Certificate* self, diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_Certificate_subject_result {union { fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_Certificate_subject_result;
    fatoora_Certificate_subject_result fatoora_Certificate_subject(const fatoora::capi::Certificate* self, diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_Certificate_issuer_result {union { fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_Certificate_issuer_result;
    fatoora_Certificate_issuer_result fatoora_Certificate_issuer(const fatoora::capi::Certificate* self, diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_Certificate_serial_number_result {union { fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_Certificate_serial_number_result;
    fatoora_Certificate_serial_number_result fatoora_Certificate_serial_number(const fatoora::capi::Certificate* self, diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_Certificate_not_before_result {union { fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_Certificate_not_before_result;
    fatoora_Certificate_not_before_result fatoora_Certificate_not_before(const fatoora::capi::Certificate* self, diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_Certificate_not_after_result {union { fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_Certificate_not_after_result;
    fatoora_Certificate_not_after_result fatoora_Certificate_not_after(const fatoora::capi::Certificate* self, diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_Certificate_vat_number_result { bool is_ok;} fatoora_Certificate_vat_number_result;
    fatoora_Certificate_vat_number_result fatoora_Certificate_vat_number(const fatoora::capi::Certificate* self, diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_Certificate_invoice_types_result { bool is_ok;} fatoora_Certificate_invoice_types_result;
    fatoora_Certificate_invoice_types_result fatoora_Certificate_invoice_types(const fatoora::capi::Certificate* self, diplomat::capi::DiplomatWrite* write);

    bool fatoora_Certificate_permits_standard_invoices(const fatoora::capi::Certificate* self);

    bool fatoora_Certificate_permits_simplified_invoices(const fatoora::capi::Certificate* self);

    fatoora::capi::Bytes* fatoora_Certificate_public_key_spki_der(const fatoora::capi::Certificate* self);

    typedef struct fatoora_Certificate_public_key_result {union {fatoora::capi::PublicKey* ok; fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_Certificate_public_key_result;
    fatoora_Certificate_public_key_result fatoora_Certificate_public_key(const fatoora::capi::Certificate* self);

    void fatoora_Certificate_destroy(Certificate* self);

    } // extern "C"
} // namespace capi
} // namespace

inline diplomat::result<std::unique_ptr<fatoora::Certificate>, std::unique_ptr<fatoora::BindingError>> fatoora::Certificate::from_pem(std::string_view pem) {
    auto result = fatoora::capi::fatoora_Certificate_from_pem({pem.data(), pem.size()});
    return result.is_ok ? diplomat::result<std::unique_ptr<fatoora::Certificate>, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::unique_ptr<fatoora::Certificate>>(std::unique_ptr<fatoora::Certificate>(fatoora::Certificate::FromFFI(result.ok)))) : diplomat::result<std::unique_ptr<fatoora::Certificate>, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::unique_ptr<fatoora::Certificate>, std::unique_ptr<fatoora::BindingError>> fatoora::Certificate::from_der(diplomat::span<const uint8_t> der) {
    auto result = fatoora::capi::fatoora_Certificate_from_der({der.data(), der.size()});
    return result.is_ok ? diplomat::result<std::unique_ptr<fatoora::Certificate>, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::unique_ptr<fatoora::Certificate>>(std::unique_ptr<fatoora::Certificate>(fatoora::Certificate::FromFFI(result.ok)))) : diplomat::result<std::unique_ptr<fatoora::Certificate>, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::unique_ptr<fatoora::Certificate>, std::unique_ptr<fatoora::BindingError>> fatoora::Certificate::from_binary_security_token(std::string_view token) {
    auto result = fatoora::capi::fatoora_Certificate_from_binary_security_token({token.data(), token.size()});
    return result.is_ok ? diplomat::result<std::unique_ptr<fatoora::Certificate>, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::unique_ptr<fatoora::Certificate>>(std::unique_ptr<fatoora::Certificate>(fatoora::Certificate::FromFFI(result.ok)))) : diplomat::result<std::unique_ptr<fatoora::Certificate>, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline std::unique_ptr<fatoora::Bytes> fatoora::Certificate::to_der() const {
    auto result = fatoora::capi::fatoora_Certificate_to_der(this->AsFFI());
    return std::unique_ptr<fatoora::Bytes>(fatoora::Bytes::FromFFI(result));
}

inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> fatoora::Certificate::to_pem() const {
    std::string output;
    diplomat::capi::DiplomatWrite write = diplomat::WriteFromString(output);
    auto result = fatoora::capi::fatoora_Certificate_to_pem(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::string>(std::move(output))) : diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}
template<typename W>
inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> fatoora::Certificate::to_pem_write(W& writeable) const {
    diplomat::capi::DiplomatWrite write = diplomat::WriteTrait<W>::Construct(writeable);
    auto result = fatoora::capi::fatoora_Certificate_to_pem(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::monostate>()) : diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> fatoora::Certificate::subject() const {
    std::string output;
    diplomat::capi::DiplomatWrite write = diplomat::WriteFromString(output);
    auto result = fatoora::capi::fatoora_Certificate_subject(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::string>(std::move(output))) : diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}
template<typename W>
inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> fatoora::Certificate::subject_write(W& writeable) const {
    diplomat::capi::DiplomatWrite write = diplomat::WriteTrait<W>::Construct(writeable);
    auto result = fatoora::capi::fatoora_Certificate_subject(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::monostate>()) : diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> fatoora::Certificate::issuer() const {
    std::string output;
    diplomat::capi::DiplomatWrite write = diplomat::WriteFromString(output);
    auto result = fatoora::capi::fatoora_Certificate_issuer(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::string>(std::move(output))) : diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}
template<typename W>
inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> fatoora::Certificate::issuer_write(W& writeable) const {
    diplomat::capi::DiplomatWrite write = diplomat::WriteTrait<W>::Construct(writeable);
    auto result = fatoora::capi::fatoora_Certificate_issuer(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::monostate>()) : diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> fatoora::Certificate::serial_number() const {
    std::string output;
    diplomat::capi::DiplomatWrite write = diplomat::WriteFromString(output);
    auto result = fatoora::capi::fatoora_Certificate_serial_number(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::string>(std::move(output))) : diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}
template<typename W>
inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> fatoora::Certificate::serial_number_write(W& writeable) const {
    diplomat::capi::DiplomatWrite write = diplomat::WriteTrait<W>::Construct(writeable);
    auto result = fatoora::capi::fatoora_Certificate_serial_number(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::monostate>()) : diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> fatoora::Certificate::not_before() const {
    std::string output;
    diplomat::capi::DiplomatWrite write = diplomat::WriteFromString(output);
    auto result = fatoora::capi::fatoora_Certificate_not_before(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::string>(std::move(output))) : diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}
template<typename W>
inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> fatoora::Certificate::not_before_write(W& writeable) const {
    diplomat::capi::DiplomatWrite write = diplomat::WriteTrait<W>::Construct(writeable);
    auto result = fatoora::capi::fatoora_Certificate_not_before(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::monostate>()) : diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> fatoora::Certificate::not_after() const {
    std::string output;
    diplomat::capi::DiplomatWrite write = diplomat::WriteFromString(output);
    auto result = fatoora::capi::fatoora_Certificate_not_after(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::string>(std::move(output))) : diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}
template<typename W>
inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> fatoora::Certificate::not_after_write(W& writeable) const {
    diplomat::capi::DiplomatWrite write = diplomat::WriteTrait<W>::Construct(writeable);
    auto result = fatoora::capi::fatoora_Certificate_not_after(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::monostate>()) : diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline std::optional<std::string> fatoora::Certificate::vat_number() const {
    std::string output;
    diplomat::capi::DiplomatWrite write = diplomat::WriteFromString(output);
    auto result = fatoora::capi::fatoora_Certificate_vat_number(this->AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> fatoora::Certificate::vat_number_write(W& writeable) const {
    diplomat::capi::DiplomatWrite write = diplomat::WriteTrait<W>::Construct(writeable);
    auto result = fatoora::capi::fatoora_Certificate_vat_number(this->AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>(std::monostate()) : std::nullopt;
}

inline std::optional<std::string> fatoora::Certificate::invoice_types() const {
    std::string output;
    diplomat::capi::DiplomatWrite write = diplomat::WriteFromString(output);
    auto result = fatoora::capi::fatoora_Certificate_invoice_types(this->AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> fatoora::Certificate::invoice_types_write(W& writeable) const {
    diplomat::capi::DiplomatWrite write = diplomat::WriteTrait<W>::Construct(writeable);
    auto result = fatoora::capi::fatoora_Certificate_invoice_types(this->AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>(std::monostate()) : std::nullopt;
}

inline bool fatoora::Certificate::permits_standard_invoices() const {
    auto result = fatoora::capi::fatoora_Certificate_permits_standard_invoices(this->AsFFI());
    return result;
}

inline bool fatoora::Certificate::permits_simplified_invoices() const {
    auto result = fatoora::capi::fatoora_Certificate_permits_simplified_invoices(this->AsFFI());
    return result;
}

inline std::unique_ptr<fatoora::Bytes> fatoora::Certificate::public_key_spki_der() const {
    auto result = fatoora::capi::fatoora_Certificate_public_key_spki_der(this->AsFFI());
    return std::unique_ptr<fatoora::Bytes>(fatoora::Bytes::FromFFI(result));
}

inline diplomat::result<std::unique_ptr<fatoora::PublicKey>, std::unique_ptr<fatoora::BindingError>> fatoora::Certificate::public_key() const {
    auto result = fatoora::capi::fatoora_Certificate_public_key(this->AsFFI());
    return result.is_ok ? diplomat::result<std::unique_ptr<fatoora::PublicKey>, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::unique_ptr<fatoora::PublicKey>>(std::unique_ptr<fatoora::PublicKey>(fatoora::PublicKey::FromFFI(result.ok)))) : diplomat::result<std::unique_ptr<fatoora::PublicKey>, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline const fatoora::capi::Certificate* fatoora::Certificate::AsFFI() const {
    return reinterpret_cast<const fatoora::capi::Certificate*>(this);
}

inline fatoora::capi::Certificate* fatoora::Certificate::AsFFI() {
    return reinterpret_cast<fatoora::capi::Certificate*>(this);
}

inline const fatoora::Certificate* fatoora::Certificate::FromFFI(const fatoora::capi::Certificate* ptr) {
    return reinterpret_cast<const fatoora::Certificate*>(ptr);
}

inline fatoora::Certificate* fatoora::Certificate::FromFFI(fatoora::capi::Certificate* ptr) {
    return reinterpret_cast<fatoora::Certificate*>(ptr);
}

inline void fatoora::Certificate::operator delete(void* ptr) {
    fatoora::capi::fatoora_Certificate_destroy(reinterpret_cast<fatoora::capi::Certificate*>(ptr));
}


#endif // fatoora_Certificate_HPP
