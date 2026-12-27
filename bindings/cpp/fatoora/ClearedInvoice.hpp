#ifndef fatoora_ClearedInvoice_HPP
#define fatoora_ClearedInvoice_HPP

#include "ClearedInvoice.d.hpp"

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
#include "Certificate.hpp"


namespace fatoora {
namespace capi {
    extern "C" {

    typedef struct fatoora_ClearedInvoice_xml_result {union { fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_ClearedInvoice_xml_result;
    fatoora_ClearedInvoice_xml_result fatoora_ClearedInvoice_xml(const fatoora::capi::ClearedInvoice* self, diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_ClearedInvoice_uuid_result {union { fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_ClearedInvoice_uuid_result;
    fatoora_ClearedInvoice_uuid_result fatoora_ClearedInvoice_uuid(const fatoora::capi::ClearedInvoice* self, diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_ClearedInvoice_invoice_hash_result {union { fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_ClearedInvoice_invoice_hash_result;
    fatoora_ClearedInvoice_invoice_hash_result fatoora_ClearedInvoice_invoice_hash(const fatoora::capi::ClearedInvoice* self, diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_ClearedInvoice_qr_code_result {union { fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_ClearedInvoice_qr_code_result;
    fatoora_ClearedInvoice_qr_code_result fatoora_ClearedInvoice_qr_code(const fatoora::capi::ClearedInvoice* self, diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_ClearedInvoice_verify_signature_result {union { fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_ClearedInvoice_verify_signature_result;
    fatoora_ClearedInvoice_verify_signature_result fatoora_ClearedInvoice_verify_signature(const fatoora::capi::ClearedInvoice* self);

    typedef struct fatoora_ClearedInvoice_signer_certificate_result {union {fatoora::capi::Certificate* ok; fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_ClearedInvoice_signer_certificate_result;
    fatoora_ClearedInvoice_signer_certificate_result fatoora_ClearedInvoice_signer_certificate(const fatoora::capi::ClearedInvoice* self);

    void fatoora_ClearedInvoice_destroy(ClearedInvoice* self);

    } // extern "C"
} // namespace capi
} // namespace

inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> fatoora::ClearedInvoice::xml() const {
    std::string output;
    diplomat::capi::DiplomatWrite write = diplomat::WriteFromString(output);
    auto result = fatoora::capi::fatoora_ClearedInvoice_xml(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::string>(std::move(output))) : diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}
template<typename W>
inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> fatoora::ClearedInvoice::xml_write(W& writeable) const {
    diplomat::capi::DiplomatWrite write = diplomat::WriteTrait<W>::Construct(writeable);
    auto result = fatoora::capi::fatoora_ClearedInvoice_xml(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::monostate>()) : diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> fatoora::ClearedInvoice::uuid() const {
    std::string output;
    diplomat::capi::DiplomatWrite write = diplomat::WriteFromString(output);
    auto result = fatoora::capi::fatoora_ClearedInvoice_uuid(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::string>(std::move(output))) : diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}
template<typename W>
inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> fatoora::ClearedInvoice::uuid_write(W& writeable) const {
    diplomat::capi::DiplomatWrite write = diplomat::WriteTrait<W>::Construct(writeable);
    auto result = fatoora::capi::fatoora_ClearedInvoice_uuid(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::monostate>()) : diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> fatoora::ClearedInvoice::invoice_hash() const {
    std::string output;
    diplomat::capi::DiplomatWrite write = diplomat::WriteFromString(output);
    auto result = fatoora::capi::fatoora_ClearedInvoice_invoice_hash(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::string>(std::move(output))) : diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}
template<typename W>
inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> fatoora::ClearedInvoice::invoice_hash_write(W& writeable) const {
    diplomat::capi::DiplomatWrite write = diplomat::WriteTrait<W>::Construct(writeable);
    auto result = fatoora::capi::fatoora_ClearedInvoice_invoice_hash(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::monostate>()) : diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> fatoora::ClearedInvoice::qr_code() const {
    std::string output;
    diplomat::capi::DiplomatWrite write = diplomat::WriteFromString(output);
    auto result = fatoora::capi::fatoora_ClearedInvoice_qr_code(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::string>(std::move(output))) : diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}
template<typename W>
inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> fatoora::ClearedInvoice::qr_code_write(W& writeable) const {
    diplomat::capi::DiplomatWrite write = diplomat::WriteTrait<W>::Construct(writeable);
    auto result = fatoora::capi::fatoora_ClearedInvoice_qr_code(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::monostate>()) : diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> fatoora::ClearedInvoice::verify_signature() const {
    auto result = fatoora::capi::fatoora_ClearedInvoice_verify_signature(this->AsFFI());
    return result.is_ok ? diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::monostate>()) : diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::unique_ptr<fatoora::Certificate>, std::unique_ptr<fatoora::BindingError>> fatoora::ClearedInvoice::signer_certificate() const {
    auto result = fatoora::capi::fatoora_ClearedInvoice_signer_certificate(this->AsFFI());
    return result.is_ok ? diplomat::result<std::unique_ptr<fatoora::Certificate>, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::unique_ptr<fatoora::Certificate>>(std::unique_ptr<fatoora::Certificate>(fatoora::Certificate::FromFFI(result.ok)))) : diplomat::result<std::unique_ptr<fatoora::Certificate>, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline const fatoora::capi::ClearedInvoice* fatoora::ClearedInvoice::AsFFI() const {
    return reinterpret_cast<const fatoora::capi::ClearedInvoice*>(this);
}

inline fatoora::capi::ClearedInvoice* fatoora::ClearedInvoice::AsFFI() {
    return reinterpret_cast<fatoora::capi::ClearedInvoice*>(this);
}

inline const fatoora::ClearedInvoice* fatoora::ClearedInvoice::FromFFI(const fatoora::capi::ClearedInvoice* ptr) {
    return reinterpret_cast<const fatoora::ClearedInvoice*>(ptr);
}

inline fatoora::ClearedInvoice* fatoora::ClearedInvoice::FromFFI(fatoora::capi::ClearedInvoice* ptr) {
    return reinterpret_cast<fatoora::ClearedInvoice*>(ptr);
}

inline void fatoora::ClearedInvoice::operator delete(void* ptr) {
    fatoora::capi::fatoora_ClearedInvoice_destroy(reinterpret_cast<fatoora::capi::ClearedInvoice*>(ptr));
}


#endif // fatoora_ClearedInvoice_HPP
