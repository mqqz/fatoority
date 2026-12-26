#ifndef fatoora_ChainPosition_HPP
#define fatoora_ChainPosition_HPP

#include "ChainPosition.d.hpp"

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
#include "FinalizedInvoice.hpp"
#include "SignedInvoice.hpp"


namespace fatoora {
namespace capi {
    extern "C" {

    fatoora::capi::ChainPosition* fatoora_ChainPosition_first(void);

    typedef struct fatoora_ChainPosition_after_result {union {fatoora::capi::ChainPosition* ok; fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_ChainPosition_after_result;
    fatoora_ChainPosition_after_result fatoora_ChainPosition_after(uint64_t previous_counter, diplomat::capi::DiplomatStringView previous_hash);

    typedef struct fatoora_ChainPosition_after_invoice_result {union {fatoora::capi::ChainPosition* ok; fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_ChainPosition_after_invoice_result;
    fatoora_ChainPosition_after_invoice_result fatoora_ChainPosition_after_invoice(const fatoora::capi::SignedInvoice* previous);

    uint64_t fatoora_ChainPosition_invoice_counter(const fatoora::capi::ChainPosition* self);

    typedef struct fatoora_ChainPosition_previous_invoice_hash_result {union { fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_ChainPosition_previous_invoice_hash_result;
    fatoora_ChainPosition_previous_invoice_hash_result fatoora_ChainPosition_previous_invoice_hash(const fatoora::capi::ChainPosition* self, diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_ChainPosition_check_finalized_result {union { fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_ChainPosition_check_finalized_result;
    fatoora_ChainPosition_check_finalized_result fatoora_ChainPosition_check_finalized(const fatoora::capi::ChainPosition* self, const fatoora::capi::FinalizedInvoice* invoice);

    typedef struct fatoora_ChainPosition_check_signed_result {union { fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_ChainPosition_check_signed_result;
    fatoora_ChainPosition_check_signed_result fatoora_ChainPosition_check_signed(const fatoora::capi::ChainPosition* self, const fatoora::capi::SignedInvoice* invoice);

    void fatoora_ChainPosition_destroy(ChainPosition* self);

    } // extern "C"
} // namespace capi
} // namespace

inline std::unique_ptr<fatoora::ChainPosition> fatoora::ChainPosition::first() {
    auto result = fatoora::capi::fatoora_ChainPosition_first();
    return std::unique_ptr<fatoora::ChainPosition>(fatoora::ChainPosition::FromFFI(result));
}

inline diplomat::result<std::unique_ptr<fatoora::ChainPosition>, std::unique_ptr<fatoora::BindingError>> fatoora::ChainPosition::after(uint64_t previous_counter, std::string_view previous_hash) {
    auto result = fatoora::capi::fatoora_ChainPosition_after(previous_counter,
        {previous_hash.data(), previous_hash.size()});
    return result.is_ok ? diplomat::result<std::unique_ptr<fatoora::ChainPosition>, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::unique_ptr<fatoora::ChainPosition>>(std::unique_ptr<fatoora::ChainPosition>(fatoora::ChainPosition::FromFFI(result.ok)))) : diplomat::result<std::unique_ptr<fatoora::ChainPosition>, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::unique_ptr<fatoora::ChainPosition>, std::unique_ptr<fatoora::BindingError>> fatoora::ChainPosition::after_invoice(const fatoora::SignedInvoice& previous) {
    auto result = fatoora::capi::fatoora_ChainPosition_after_invoice(previous.AsFFI());
    return result.is_ok ? diplomat::result<std::unique_ptr<fatoora::ChainPosition>, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::unique_ptr<fatoora::ChainPosition>>(std::unique_ptr<fatoora::ChainPosition>(fatoora::ChainPosition::FromFFI(result.ok)))) : diplomat::result<std::unique_ptr<fatoora::ChainPosition>, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline uint64_t fatoora::ChainPosition::invoice_counter() const {
    auto result = fatoora::capi::fatoora_ChainPosition_invoice_counter(this->AsFFI());
    return result;
}

inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> fatoora::ChainPosition::previous_invoice_hash() const {
    std::string output;
    diplomat::capi::DiplomatWrite write = diplomat::WriteFromString(output);
    auto result = fatoora::capi::fatoora_ChainPosition_previous_invoice_hash(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::string>(std::move(output))) : diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}
template<typename W>
inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> fatoora::ChainPosition::previous_invoice_hash_write(W& writeable) const {
    diplomat::capi::DiplomatWrite write = diplomat::WriteTrait<W>::Construct(writeable);
    auto result = fatoora::capi::fatoora_ChainPosition_previous_invoice_hash(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::monostate>()) : diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> fatoora::ChainPosition::check_finalized(const fatoora::FinalizedInvoice& invoice) const {
    auto result = fatoora::capi::fatoora_ChainPosition_check_finalized(this->AsFFI(),
        invoice.AsFFI());
    return result.is_ok ? diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::monostate>()) : diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> fatoora::ChainPosition::check_signed(const fatoora::SignedInvoice& invoice) const {
    auto result = fatoora::capi::fatoora_ChainPosition_check_signed(this->AsFFI(),
        invoice.AsFFI());
    return result.is_ok ? diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::monostate>()) : diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline const fatoora::capi::ChainPosition* fatoora::ChainPosition::AsFFI() const {
    return reinterpret_cast<const fatoora::capi::ChainPosition*>(this);
}

inline fatoora::capi::ChainPosition* fatoora::ChainPosition::AsFFI() {
    return reinterpret_cast<fatoora::capi::ChainPosition*>(this);
}

inline const fatoora::ChainPosition* fatoora::ChainPosition::FromFFI(const fatoora::capi::ChainPosition* ptr) {
    return reinterpret_cast<const fatoora::ChainPosition*>(ptr);
}

inline fatoora::ChainPosition* fatoora::ChainPosition::FromFFI(fatoora::capi::ChainPosition* ptr) {
    return reinterpret_cast<fatoora::ChainPosition*>(ptr);
}

inline void fatoora::ChainPosition::operator delete(void* ptr) {
    fatoora::capi::fatoora_ChainPosition_destroy(reinterpret_cast<fatoora::capi::ChainPosition*>(ptr));
}


#endif // fatoora_ChainPosition_HPP
