#ifndef _NATIVE_LocallyValidatedInvoice_HPP
#define _NATIVE_LocallyValidatedInvoice_HPP

#include "LocallyValidatedInvoice.d.hpp"

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <memory>
#include <functional>
#include <optional>
#include <cstdlib>
#include "BindingError.hpp"
#include "SignedInvoice.hpp"
#include "ZatcaFinding.hpp"
#include "ZatcaValidationReport.hpp"
#include "diplomat_runtime.hpp"


namespace _native {
namespace capi {
    extern "C" {

    _native::capi::SignedInvoice* fatoora_LocallyValidatedInvoice_invoice(const _native::capi::LocallyValidatedInvoice* self);

    _native::capi::ZatcaValidationReport* fatoora_LocallyValidatedInvoice_report(const _native::capi::LocallyValidatedInvoice* self);

    size_t fatoora_LocallyValidatedInvoice_warnings_len(const _native::capi::LocallyValidatedInvoice* self);

    typedef struct fatoora_LocallyValidatedInvoice_warning_result {union {_native::capi::ZatcaFinding* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_LocallyValidatedInvoice_warning_result;
    fatoora_LocallyValidatedInvoice_warning_result fatoora_LocallyValidatedInvoice_warning(const _native::capi::LocallyValidatedInvoice* self, size_t index);

    void fatoora_LocallyValidatedInvoice_destroy(LocallyValidatedInvoice* self);

    } // extern "C"
} // namespace capi
} // namespace

inline std::unique_ptr<_native::SignedInvoice> _native::LocallyValidatedInvoice::invoice() const {
    auto result = _native::capi::fatoora_LocallyValidatedInvoice_invoice(this->AsFFI());
    return std::unique_ptr<_native::SignedInvoice>(_native::SignedInvoice::FromFFI(result));
}

inline std::unique_ptr<_native::ZatcaValidationReport> _native::LocallyValidatedInvoice::report() const {
    auto result = _native::capi::fatoora_LocallyValidatedInvoice_report(this->AsFFI());
    return std::unique_ptr<_native::ZatcaValidationReport>(_native::ZatcaValidationReport::FromFFI(result));
}

inline size_t _native::LocallyValidatedInvoice::warnings_len() const {
    auto result = _native::capi::fatoora_LocallyValidatedInvoice_warnings_len(this->AsFFI());
    return result;
}

inline _native::diplomat::result<std::unique_ptr<_native::ZatcaFinding>, std::unique_ptr<_native::BindingError>> _native::LocallyValidatedInvoice::warning(size_t index) const {
    auto result = _native::capi::fatoora_LocallyValidatedInvoice_warning(this->AsFFI(),
        index);
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::ZatcaFinding>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::ZatcaFinding>>(std::unique_ptr<_native::ZatcaFinding>(_native::ZatcaFinding::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::ZatcaFinding>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline const _native::capi::LocallyValidatedInvoice* _native::LocallyValidatedInvoice::AsFFI() const {
    return reinterpret_cast<const _native::capi::LocallyValidatedInvoice*>(this);
}

inline _native::capi::LocallyValidatedInvoice* _native::LocallyValidatedInvoice::AsFFI() {
    return reinterpret_cast<_native::capi::LocallyValidatedInvoice*>(this);
}

inline const _native::LocallyValidatedInvoice* _native::LocallyValidatedInvoice::FromFFI(const _native::capi::LocallyValidatedInvoice* ptr) {
    return reinterpret_cast<const _native::LocallyValidatedInvoice*>(ptr);
}

inline _native::LocallyValidatedInvoice* _native::LocallyValidatedInvoice::FromFFI(_native::capi::LocallyValidatedInvoice* ptr) {
    return reinterpret_cast<_native::LocallyValidatedInvoice*>(ptr);
}

inline void _native::LocallyValidatedInvoice::operator delete(void* ptr) {
    _native::capi::fatoora_LocallyValidatedInvoice_destroy(reinterpret_cast<_native::capi::LocallyValidatedInvoice*>(ptr));
}


#endif // _NATIVE_LocallyValidatedInvoice_HPP
