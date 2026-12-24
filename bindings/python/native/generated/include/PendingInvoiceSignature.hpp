#ifndef _NATIVE_PendingInvoiceSignature_HPP
#define _NATIVE_PendingInvoiceSignature_HPP

#include "PendingInvoiceSignature.d.hpp"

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
#include "SignedInvoice.hpp"
#include "diplomat_runtime.hpp"


namespace _native {
namespace capi {
    extern "C" {

    _native::capi::Bytes* fatoora_PendingInvoiceSignature_prehash_bytes(const _native::capi::PendingInvoiceSignature* self);

    typedef struct fatoora_PendingInvoiceSignature_finish_der_result {union {_native::capi::SignedInvoice* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_PendingInvoiceSignature_finish_der_result;
    fatoora_PendingInvoiceSignature_finish_der_result fatoora_PendingInvoiceSignature_finish_der(_native::capi::PendingInvoiceSignature* self, _native::diplomat::capi::DiplomatU8View signature);

    typedef struct fatoora_PendingInvoiceSignature_finish_raw_result {union {_native::capi::SignedInvoice* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_PendingInvoiceSignature_finish_raw_result;
    fatoora_PendingInvoiceSignature_finish_raw_result fatoora_PendingInvoiceSignature_finish_raw(_native::capi::PendingInvoiceSignature* self, _native::diplomat::capi::DiplomatU8View signature);

    void fatoora_PendingInvoiceSignature_destroy(PendingInvoiceSignature* self);

    } // extern "C"
} // namespace capi
} // namespace

inline std::unique_ptr<_native::Bytes> _native::PendingInvoiceSignature::prehash_bytes() const {
    auto result = _native::capi::fatoora_PendingInvoiceSignature_prehash_bytes(this->AsFFI());
    return std::unique_ptr<_native::Bytes>(_native::Bytes::FromFFI(result));
}

inline _native::diplomat::result<std::unique_ptr<_native::SignedInvoice>, std::unique_ptr<_native::BindingError>> _native::PendingInvoiceSignature::finish_der(_native::diplomat::span<const uint8_t> signature) {
    auto result = _native::capi::fatoora_PendingInvoiceSignature_finish_der(this->AsFFI(),
        {signature.data(), signature.size()});
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::SignedInvoice>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::SignedInvoice>>(std::unique_ptr<_native::SignedInvoice>(_native::SignedInvoice::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::SignedInvoice>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::unique_ptr<_native::SignedInvoice>, std::unique_ptr<_native::BindingError>> _native::PendingInvoiceSignature::finish_raw(_native::diplomat::span<const uint8_t> signature) {
    auto result = _native::capi::fatoora_PendingInvoiceSignature_finish_raw(this->AsFFI(),
        {signature.data(), signature.size()});
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::SignedInvoice>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::SignedInvoice>>(std::unique_ptr<_native::SignedInvoice>(_native::SignedInvoice::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::SignedInvoice>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline const _native::capi::PendingInvoiceSignature* _native::PendingInvoiceSignature::AsFFI() const {
    return reinterpret_cast<const _native::capi::PendingInvoiceSignature*>(this);
}

inline _native::capi::PendingInvoiceSignature* _native::PendingInvoiceSignature::AsFFI() {
    return reinterpret_cast<_native::capi::PendingInvoiceSignature*>(this);
}

inline const _native::PendingInvoiceSignature* _native::PendingInvoiceSignature::FromFFI(const _native::capi::PendingInvoiceSignature* ptr) {
    return reinterpret_cast<const _native::PendingInvoiceSignature*>(ptr);
}

inline _native::PendingInvoiceSignature* _native::PendingInvoiceSignature::FromFFI(_native::capi::PendingInvoiceSignature* ptr) {
    return reinterpret_cast<_native::PendingInvoiceSignature*>(ptr);
}

inline void _native::PendingInvoiceSignature::operator delete(void* ptr) {
    _native::capi::fatoora_PendingInvoiceSignature_destroy(reinterpret_cast<_native::capi::PendingInvoiceSignature*>(ptr));
}


#endif // _NATIVE_PendingInvoiceSignature_HPP
