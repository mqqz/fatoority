#ifndef fatoora_LocallyValidatedInvoice_HPP
#define fatoora_LocallyValidatedInvoice_HPP

#include "LocallyValidatedInvoice.d.hpp"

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
#include "ZatcaFinding.hpp"
#include "ZatcaValidationReport.hpp"


namespace fatoora {
namespace capi {
    extern "C" {

    fatoora::capi::SignedInvoice* fatoora_LocallyValidatedInvoice_invoice(const fatoora::capi::LocallyValidatedInvoice* self);

    fatoora::capi::ZatcaValidationReport* fatoora_LocallyValidatedInvoice_report(const fatoora::capi::LocallyValidatedInvoice* self);

    size_t fatoora_LocallyValidatedInvoice_warnings_len(const fatoora::capi::LocallyValidatedInvoice* self);

    typedef struct fatoora_LocallyValidatedInvoice_warning_result {union {fatoora::capi::ZatcaFinding* ok; fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_LocallyValidatedInvoice_warning_result;
    fatoora_LocallyValidatedInvoice_warning_result fatoora_LocallyValidatedInvoice_warning(const fatoora::capi::LocallyValidatedInvoice* self, size_t index);

    void fatoora_LocallyValidatedInvoice_destroy(LocallyValidatedInvoice* self);

    } // extern "C"
} // namespace capi
} // namespace

inline std::unique_ptr<fatoora::SignedInvoice> fatoora::LocallyValidatedInvoice::invoice() const {
    auto result = fatoora::capi::fatoora_LocallyValidatedInvoice_invoice(this->AsFFI());
    return std::unique_ptr<fatoora::SignedInvoice>(fatoora::SignedInvoice::FromFFI(result));
}

inline std::unique_ptr<fatoora::ZatcaValidationReport> fatoora::LocallyValidatedInvoice::report() const {
    auto result = fatoora::capi::fatoora_LocallyValidatedInvoice_report(this->AsFFI());
    return std::unique_ptr<fatoora::ZatcaValidationReport>(fatoora::ZatcaValidationReport::FromFFI(result));
}

inline size_t fatoora::LocallyValidatedInvoice::warnings_len() const {
    auto result = fatoora::capi::fatoora_LocallyValidatedInvoice_warnings_len(this->AsFFI());
    return result;
}

inline diplomat::result<std::unique_ptr<fatoora::ZatcaFinding>, std::unique_ptr<fatoora::BindingError>> fatoora::LocallyValidatedInvoice::warning(size_t index) const {
    auto result = fatoora::capi::fatoora_LocallyValidatedInvoice_warning(this->AsFFI(),
        index);
    return result.is_ok ? diplomat::result<std::unique_ptr<fatoora::ZatcaFinding>, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::unique_ptr<fatoora::ZatcaFinding>>(std::unique_ptr<fatoora::ZatcaFinding>(fatoora::ZatcaFinding::FromFFI(result.ok)))) : diplomat::result<std::unique_ptr<fatoora::ZatcaFinding>, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline const fatoora::capi::LocallyValidatedInvoice* fatoora::LocallyValidatedInvoice::AsFFI() const {
    return reinterpret_cast<const fatoora::capi::LocallyValidatedInvoice*>(this);
}

inline fatoora::capi::LocallyValidatedInvoice* fatoora::LocallyValidatedInvoice::AsFFI() {
    return reinterpret_cast<fatoora::capi::LocallyValidatedInvoice*>(this);
}

inline const fatoora::LocallyValidatedInvoice* fatoora::LocallyValidatedInvoice::FromFFI(const fatoora::capi::LocallyValidatedInvoice* ptr) {
    return reinterpret_cast<const fatoora::LocallyValidatedInvoice*>(ptr);
}

inline fatoora::LocallyValidatedInvoice* fatoora::LocallyValidatedInvoice::FromFFI(fatoora::capi::LocallyValidatedInvoice* ptr) {
    return reinterpret_cast<fatoora::LocallyValidatedInvoice*>(ptr);
}

inline void fatoora::LocallyValidatedInvoice::operator delete(void* ptr) {
    fatoora::capi::fatoora_LocallyValidatedInvoice_destroy(reinterpret_cast<fatoora::capi::LocallyValidatedInvoice*>(ptr));
}


#endif // fatoora_LocallyValidatedInvoice_HPP
