#ifndef _NATIVE_ChainPosition_HPP
#define _NATIVE_ChainPosition_HPP

#include "ChainPosition.d.hpp"

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <memory>
#include <functional>
#include <optional>
#include <cstdlib>
#include "BindingError.hpp"
#include "FinalizedInvoice.hpp"
#include "SignedInvoice.hpp"
#include "diplomat_runtime.hpp"


namespace _native {
namespace capi {
    extern "C" {

    _native::capi::ChainPosition* fatoora_ChainPosition_first(void);

    typedef struct fatoora_ChainPosition_after_result {union {_native::capi::ChainPosition* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_ChainPosition_after_result;
    fatoora_ChainPosition_after_result fatoora_ChainPosition_after(uint64_t previous_counter, _native::diplomat::capi::DiplomatStringView previous_hash);

    typedef struct fatoora_ChainPosition_after_invoice_result {union {_native::capi::ChainPosition* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_ChainPosition_after_invoice_result;
    fatoora_ChainPosition_after_invoice_result fatoora_ChainPosition_after_invoice(const _native::capi::SignedInvoice* previous);

    uint64_t fatoora_ChainPosition_invoice_counter(const _native::capi::ChainPosition* self);

    typedef struct fatoora_ChainPosition_previous_invoice_hash_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_ChainPosition_previous_invoice_hash_result;
    fatoora_ChainPosition_previous_invoice_hash_result fatoora_ChainPosition_previous_invoice_hash(const _native::capi::ChainPosition* self, _native::diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_ChainPosition_check_finalized_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_ChainPosition_check_finalized_result;
    fatoora_ChainPosition_check_finalized_result fatoora_ChainPosition_check_finalized(const _native::capi::ChainPosition* self, const _native::capi::FinalizedInvoice* invoice);

    typedef struct fatoora_ChainPosition_check_signed_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_ChainPosition_check_signed_result;
    fatoora_ChainPosition_check_signed_result fatoora_ChainPosition_check_signed(const _native::capi::ChainPosition* self, const _native::capi::SignedInvoice* invoice);

    void fatoora_ChainPosition_destroy(ChainPosition* self);

    } // extern "C"
} // namespace capi
} // namespace

inline std::unique_ptr<_native::ChainPosition> _native::ChainPosition::first() {
    auto result = _native::capi::fatoora_ChainPosition_first();
    return std::unique_ptr<_native::ChainPosition>(_native::ChainPosition::FromFFI(result));
}

inline _native::diplomat::result<std::unique_ptr<_native::ChainPosition>, std::unique_ptr<_native::BindingError>> _native::ChainPosition::after(uint64_t previous_counter, std::string_view previous_hash) {
    auto result = _native::capi::fatoora_ChainPosition_after(previous_counter,
        {previous_hash.data(), previous_hash.size()});
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::ChainPosition>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::ChainPosition>>(std::unique_ptr<_native::ChainPosition>(_native::ChainPosition::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::ChainPosition>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::unique_ptr<_native::ChainPosition>, std::unique_ptr<_native::BindingError>> _native::ChainPosition::after_invoice(const _native::SignedInvoice& previous) {
    auto result = _native::capi::fatoora_ChainPosition_after_invoice(previous.AsFFI());
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::ChainPosition>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::ChainPosition>>(std::unique_ptr<_native::ChainPosition>(_native::ChainPosition::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::ChainPosition>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline uint64_t _native::ChainPosition::invoice_counter() const {
    auto result = _native::capi::fatoora_ChainPosition_invoice_counter(this->AsFFI());
    return result;
}

inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> _native::ChainPosition::previous_invoice_hash() const {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_ChainPosition_previous_invoice_hash(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::string>(std::move(output))) : _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}
template<typename W>
inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::ChainPosition::previous_invoice_hash_write(W& writeable) const {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_ChainPosition_previous_invoice_hash(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::ChainPosition::check_finalized(const _native::FinalizedInvoice& invoice) const {
    auto result = _native::capi::fatoora_ChainPosition_check_finalized(this->AsFFI(),
        invoice.AsFFI());
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::ChainPosition::check_signed(const _native::SignedInvoice& invoice) const {
    auto result = _native::capi::fatoora_ChainPosition_check_signed(this->AsFFI(),
        invoice.AsFFI());
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline const _native::capi::ChainPosition* _native::ChainPosition::AsFFI() const {
    return reinterpret_cast<const _native::capi::ChainPosition*>(this);
}

inline _native::capi::ChainPosition* _native::ChainPosition::AsFFI() {
    return reinterpret_cast<_native::capi::ChainPosition*>(this);
}

inline const _native::ChainPosition* _native::ChainPosition::FromFFI(const _native::capi::ChainPosition* ptr) {
    return reinterpret_cast<const _native::ChainPosition*>(ptr);
}

inline _native::ChainPosition* _native::ChainPosition::FromFFI(_native::capi::ChainPosition* ptr) {
    return reinterpret_cast<_native::ChainPosition*>(ptr);
}

inline void _native::ChainPosition::operator delete(void* ptr) {
    _native::capi::fatoora_ChainPosition_destroy(reinterpret_cast<_native::capi::ChainPosition*>(ptr));
}


#endif // _NATIVE_ChainPosition_HPP
