#ifndef fatoora_PendingCsrSignature_HPP
#define fatoora_PendingCsrSignature_HPP

#include "PendingCsrSignature.d.hpp"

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
#include "Csr.hpp"


namespace fatoora {
namespace capi {
    extern "C" {

    diplomat::capi::DiplomatU8View fatoora_PendingCsrSignature_prehash(const fatoora::capi::PendingCsrSignature* self);

    typedef struct fatoora_PendingCsrSignature_finish_der_result {union {fatoora::capi::Csr* ok; fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_PendingCsrSignature_finish_der_result;
    fatoora_PendingCsrSignature_finish_der_result fatoora_PendingCsrSignature_finish_der(fatoora::capi::PendingCsrSignature* self, diplomat::capi::DiplomatU8View signature);

    typedef struct fatoora_PendingCsrSignature_finish_raw_result {union {fatoora::capi::Csr* ok; fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_PendingCsrSignature_finish_raw_result;
    fatoora_PendingCsrSignature_finish_raw_result fatoora_PendingCsrSignature_finish_raw(fatoora::capi::PendingCsrSignature* self, diplomat::capi::DiplomatU8View signature);

    void fatoora_PendingCsrSignature_destroy(PendingCsrSignature* self);

    } // extern "C"
} // namespace capi
} // namespace

inline diplomat::span<const uint8_t> fatoora::PendingCsrSignature::prehash() const DIPLOMAT_LIFETIME_BOUND {
    auto result = fatoora::capi::fatoora_PendingCsrSignature_prehash(this->AsFFI());
    return diplomat::span<const uint8_t>(result.data, result.len);
}

inline diplomat::result<std::unique_ptr<fatoora::Csr>, std::unique_ptr<fatoora::BindingError>> fatoora::PendingCsrSignature::finish_der(diplomat::span<const uint8_t> signature) {
    auto result = fatoora::capi::fatoora_PendingCsrSignature_finish_der(this->AsFFI(),
        {signature.data(), signature.size()});
    return result.is_ok ? diplomat::result<std::unique_ptr<fatoora::Csr>, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::unique_ptr<fatoora::Csr>>(std::unique_ptr<fatoora::Csr>(fatoora::Csr::FromFFI(result.ok)))) : diplomat::result<std::unique_ptr<fatoora::Csr>, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::unique_ptr<fatoora::Csr>, std::unique_ptr<fatoora::BindingError>> fatoora::PendingCsrSignature::finish_raw(diplomat::span<const uint8_t> signature) {
    auto result = fatoora::capi::fatoora_PendingCsrSignature_finish_raw(this->AsFFI(),
        {signature.data(), signature.size()});
    return result.is_ok ? diplomat::result<std::unique_ptr<fatoora::Csr>, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::unique_ptr<fatoora::Csr>>(std::unique_ptr<fatoora::Csr>(fatoora::Csr::FromFFI(result.ok)))) : diplomat::result<std::unique_ptr<fatoora::Csr>, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline const fatoora::capi::PendingCsrSignature* fatoora::PendingCsrSignature::AsFFI() const {
    return reinterpret_cast<const fatoora::capi::PendingCsrSignature*>(this);
}

inline fatoora::capi::PendingCsrSignature* fatoora::PendingCsrSignature::AsFFI() {
    return reinterpret_cast<fatoora::capi::PendingCsrSignature*>(this);
}

inline const fatoora::PendingCsrSignature* fatoora::PendingCsrSignature::FromFFI(const fatoora::capi::PendingCsrSignature* ptr) {
    return reinterpret_cast<const fatoora::PendingCsrSignature*>(ptr);
}

inline fatoora::PendingCsrSignature* fatoora::PendingCsrSignature::FromFFI(fatoora::capi::PendingCsrSignature* ptr) {
    return reinterpret_cast<fatoora::PendingCsrSignature*>(ptr);
}

inline void fatoora::PendingCsrSignature::operator delete(void* ptr) {
    fatoora::capi::fatoora_PendingCsrSignature_destroy(reinterpret_cast<fatoora::capi::PendingCsrSignature*>(ptr));
}


#endif // fatoora_PendingCsrSignature_HPP
