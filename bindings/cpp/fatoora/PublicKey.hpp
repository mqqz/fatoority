#ifndef fatoora_PublicKey_HPP
#define fatoora_PublicKey_HPP

#include "PublicKey.d.hpp"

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


namespace fatoora {
namespace capi {
    extern "C" {

    typedef struct fatoora_PublicKey_from_spki_der_result {union {fatoora::capi::PublicKey* ok; fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_PublicKey_from_spki_der_result;
    fatoora_PublicKey_from_spki_der_result fatoora_PublicKey_from_spki_der(diplomat::capi::DiplomatU8View der);

    typedef struct fatoora_PublicKey_from_spki_pem_result {union {fatoora::capi::PublicKey* ok; fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_PublicKey_from_spki_pem_result;
    fatoora_PublicKey_from_spki_pem_result fatoora_PublicKey_from_spki_pem(diplomat::capi::DiplomatStringView pem);

    typedef struct fatoora_PublicKey_from_sec1_result {union {fatoora::capi::PublicKey* ok; fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_PublicKey_from_sec1_result;
    fatoora_PublicKey_from_sec1_result fatoora_PublicKey_from_sec1(diplomat::capi::DiplomatU8View point);

    fatoora::capi::Bytes* fatoora_PublicKey_to_spki_der(const fatoora::capi::PublicKey* self);

    typedef struct fatoora_PublicKey_to_spki_pem_result {union { fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_PublicKey_to_spki_pem_result;
    fatoora_PublicKey_to_spki_pem_result fatoora_PublicKey_to_spki_pem(const fatoora::capi::PublicKey* self, diplomat::capi::DiplomatWrite* write);

    fatoora::capi::Bytes* fatoora_PublicKey_to_sec1(const fatoora::capi::PublicKey* self);

    void fatoora_PublicKey_destroy(PublicKey* self);

    } // extern "C"
} // namespace capi
} // namespace

inline diplomat::result<std::unique_ptr<fatoora::PublicKey>, std::unique_ptr<fatoora::BindingError>> fatoora::PublicKey::from_spki_der(diplomat::span<const uint8_t> der) {
    auto result = fatoora::capi::fatoora_PublicKey_from_spki_der({der.data(), der.size()});
    return result.is_ok ? diplomat::result<std::unique_ptr<fatoora::PublicKey>, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::unique_ptr<fatoora::PublicKey>>(std::unique_ptr<fatoora::PublicKey>(fatoora::PublicKey::FromFFI(result.ok)))) : diplomat::result<std::unique_ptr<fatoora::PublicKey>, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::unique_ptr<fatoora::PublicKey>, std::unique_ptr<fatoora::BindingError>> fatoora::PublicKey::from_spki_pem(std::string_view pem) {
    auto result = fatoora::capi::fatoora_PublicKey_from_spki_pem({pem.data(), pem.size()});
    return result.is_ok ? diplomat::result<std::unique_ptr<fatoora::PublicKey>, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::unique_ptr<fatoora::PublicKey>>(std::unique_ptr<fatoora::PublicKey>(fatoora::PublicKey::FromFFI(result.ok)))) : diplomat::result<std::unique_ptr<fatoora::PublicKey>, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::unique_ptr<fatoora::PublicKey>, std::unique_ptr<fatoora::BindingError>> fatoora::PublicKey::from_sec1(diplomat::span<const uint8_t> point) {
    auto result = fatoora::capi::fatoora_PublicKey_from_sec1({point.data(), point.size()});
    return result.is_ok ? diplomat::result<std::unique_ptr<fatoora::PublicKey>, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::unique_ptr<fatoora::PublicKey>>(std::unique_ptr<fatoora::PublicKey>(fatoora::PublicKey::FromFFI(result.ok)))) : diplomat::result<std::unique_ptr<fatoora::PublicKey>, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline std::unique_ptr<fatoora::Bytes> fatoora::PublicKey::to_spki_der() const {
    auto result = fatoora::capi::fatoora_PublicKey_to_spki_der(this->AsFFI());
    return std::unique_ptr<fatoora::Bytes>(fatoora::Bytes::FromFFI(result));
}

inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> fatoora::PublicKey::to_spki_pem() const {
    std::string output;
    diplomat::capi::DiplomatWrite write = diplomat::WriteFromString(output);
    auto result = fatoora::capi::fatoora_PublicKey_to_spki_pem(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::string>(std::move(output))) : diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}
template<typename W>
inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> fatoora::PublicKey::to_spki_pem_write(W& writeable) const {
    diplomat::capi::DiplomatWrite write = diplomat::WriteTrait<W>::Construct(writeable);
    auto result = fatoora::capi::fatoora_PublicKey_to_spki_pem(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::monostate>()) : diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline std::unique_ptr<fatoora::Bytes> fatoora::PublicKey::to_sec1() const {
    auto result = fatoora::capi::fatoora_PublicKey_to_sec1(this->AsFFI());
    return std::unique_ptr<fatoora::Bytes>(fatoora::Bytes::FromFFI(result));
}

inline const fatoora::capi::PublicKey* fatoora::PublicKey::AsFFI() const {
    return reinterpret_cast<const fatoora::capi::PublicKey*>(this);
}

inline fatoora::capi::PublicKey* fatoora::PublicKey::AsFFI() {
    return reinterpret_cast<fatoora::capi::PublicKey*>(this);
}

inline const fatoora::PublicKey* fatoora::PublicKey::FromFFI(const fatoora::capi::PublicKey* ptr) {
    return reinterpret_cast<const fatoora::PublicKey*>(ptr);
}

inline fatoora::PublicKey* fatoora::PublicKey::FromFFI(fatoora::capi::PublicKey* ptr) {
    return reinterpret_cast<fatoora::PublicKey*>(ptr);
}

inline void fatoora::PublicKey::operator delete(void* ptr) {
    fatoora::capi::fatoora_PublicKey_destroy(reinterpret_cast<fatoora::capi::PublicKey*>(ptr));
}


#endif // fatoora_PublicKey_HPP
