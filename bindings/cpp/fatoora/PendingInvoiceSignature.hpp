#ifndef fatoora_PendingInvoiceSignature_HPP
#define fatoora_PendingInvoiceSignature_HPP

#include "PendingInvoiceSignature.d.hpp"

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
#include "SignedInvoice.hpp"


namespace fatoora {
namespace capi {
    extern "C" {

    diplomat::capi::DiplomatU8View fatoora_PendingInvoiceSignature_prehash(const fatoora::capi::PendingInvoiceSignature* self);

    typedef struct fatoora_PendingInvoiceSignature_finish_der_result {union {fatoora::capi::SignedInvoice* ok; fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_PendingInvoiceSignature_finish_der_result;
    fatoora_PendingInvoiceSignature_finish_der_result fatoora_PendingInvoiceSignature_finish_der(fatoora::capi::PendingInvoiceSignature* self, diplomat::capi::DiplomatU8View signature);

    typedef struct fatoora_PendingInvoiceSignature_finish_raw_result {union {fatoora::capi::SignedInvoice* ok; fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_PendingInvoiceSignature_finish_raw_result;
    fatoora_PendingInvoiceSignature_finish_raw_result fatoora_PendingInvoiceSignature_finish_raw(fatoora::capi::PendingInvoiceSignature* self, diplomat::capi::DiplomatU8View signature);

    void fatoora_PendingInvoiceSignature_destroy(PendingInvoiceSignature* self);

    } // extern "C"
} // namespace capi
} // namespace

inline diplomat::span<const uint8_t> fatoora::PendingInvoiceSignature::prehash() const DIPLOMAT_LIFETIME_BOUND {
    auto result = fatoora::capi::fatoora_PendingInvoiceSignature_prehash(this->AsFFI());
    return diplomat::span<const uint8_t>(result.data, result.len);
}

inline diplomat::result<std::unique_ptr<fatoora::SignedInvoice>, std::unique_ptr<fatoora::BindingError>> fatoora::PendingInvoiceSignature::finish_der(diplomat::span<const uint8_t> signature) {
    auto result = fatoora::capi::fatoora_PendingInvoiceSignature_finish_der(this->AsFFI(),
        {signature.data(), signature.size()});
    return result.is_ok ? diplomat::result<std::unique_ptr<fatoora::SignedInvoice>, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::unique_ptr<fatoora::SignedInvoice>>(std::unique_ptr<fatoora::SignedInvoice>(fatoora::SignedInvoice::FromFFI(result.ok)))) : diplomat::result<std::unique_ptr<fatoora::SignedInvoice>, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::unique_ptr<fatoora::SignedInvoice>, std::unique_ptr<fatoora::BindingError>> fatoora::PendingInvoiceSignature::finish_raw(diplomat::span<const uint8_t> signature) {
    auto result = fatoora::capi::fatoora_PendingInvoiceSignature_finish_raw(this->AsFFI(),
        {signature.data(), signature.size()});
    return result.is_ok ? diplomat::result<std::unique_ptr<fatoora::SignedInvoice>, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::unique_ptr<fatoora::SignedInvoice>>(std::unique_ptr<fatoora::SignedInvoice>(fatoora::SignedInvoice::FromFFI(result.ok)))) : diplomat::result<std::unique_ptr<fatoora::SignedInvoice>, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline const fatoora::capi::PendingInvoiceSignature* fatoora::PendingInvoiceSignature::AsFFI() const {
    return reinterpret_cast<const fatoora::capi::PendingInvoiceSignature*>(this);
}

inline fatoora::capi::PendingInvoiceSignature* fatoora::PendingInvoiceSignature::AsFFI() {
    return reinterpret_cast<fatoora::capi::PendingInvoiceSignature*>(this);
}

inline const fatoora::PendingInvoiceSignature* fatoora::PendingInvoiceSignature::FromFFI(const fatoora::capi::PendingInvoiceSignature* ptr) {
    return reinterpret_cast<const fatoora::PendingInvoiceSignature*>(ptr);
}

inline fatoora::PendingInvoiceSignature* fatoora::PendingInvoiceSignature::FromFFI(fatoora::capi::PendingInvoiceSignature* ptr) {
    return reinterpret_cast<fatoora::PendingInvoiceSignature*>(ptr);
}

inline void fatoora::PendingInvoiceSignature::operator delete(void* ptr) {
    fatoora::capi::fatoora_PendingInvoiceSignature_destroy(reinterpret_cast<fatoora::capi::PendingInvoiceSignature*>(ptr));
}


#endif // fatoora_PendingInvoiceSignature_HPP
