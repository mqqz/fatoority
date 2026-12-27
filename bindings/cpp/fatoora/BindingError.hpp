#ifndef fatoora_BindingError_HPP
#define fatoora_BindingError_HPP

#include "BindingError.d.hpp"

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <memory>
#include <functional>
#include <optional>
#include <cstdlib>
#include "../diplomat_runtime.hpp"
#include "InvoiceOutcome.hpp"
#include "ZatcaFinding.hpp"
#include "ZatcaValidationReport.hpp"


namespace fatoora {
namespace capi {
    extern "C" {

    int32_t fatoora_BindingError_code(const fatoora::capi::BindingError* self);

    void fatoora_BindingError_message(const fatoora::capi::BindingError* self, diplomat::capi::DiplomatWrite* write);

    void fatoora_BindingError_details_json(const fatoora::capi::BindingError* self, diplomat::capi::DiplomatWrite* write);

    fatoora::capi::ZatcaValidationReport* fatoora_BindingError_issuance_report(const fatoora::capi::BindingError* self);

    size_t fatoora_BindingError_issuance_findings_len(const fatoora::capi::BindingError* self);

    fatoora::capi::ZatcaFinding* fatoora_BindingError_issuance_finding(const fatoora::capi::BindingError* self, size_t index);

    typedef struct fatoora_BindingError_http_status_result {union {uint16_t ok; }; bool is_ok;} fatoora_BindingError_http_status_result;
    fatoora_BindingError_http_status_result fatoora_BindingError_http_status(const fatoora::capi::BindingError* self);

    bool fatoora_BindingError_is_transient(const fatoora::capi::BindingError* self);

    bool fatoora_BindingError_is_unsent(const fatoora::capi::BindingError* self);

    bool fatoora_BindingError_should_resend_to_confirm(const fatoora::capi::BindingError* self);

    bool fatoora_BindingError_is_clearance_disabled(const fatoora::capi::BindingError* self);

    typedef struct fatoora_BindingError_retry_after_seconds_result {union {uint32_t ok; }; bool is_ok;} fatoora_BindingError_retry_after_seconds_result;
    fatoora_BindingError_retry_after_seconds_result fatoora_BindingError_retry_after_seconds(const fatoora::capi::BindingError* self);

    typedef struct fatoora_BindingError_outcome_result {union {fatoora::capi::InvoiceOutcome ok; }; bool is_ok;} fatoora_BindingError_outcome_result;
    fatoora_BindingError_outcome_result fatoora_BindingError_outcome(const fatoora::capi::BindingError* self);

    void fatoora_BindingError_destroy(BindingError* self);

    } // extern "C"
} // namespace capi
} // namespace

inline int32_t fatoora::BindingError::code() const {
    auto result = fatoora::capi::fatoora_BindingError_code(this->AsFFI());
    return result;
}

inline std::string fatoora::BindingError::message() const {
    std::string output;
    diplomat::capi::DiplomatWrite write = diplomat::WriteFromString(output);
    fatoora::capi::fatoora_BindingError_message(this->AsFFI(),
        &write);
    return output;
}
template<typename W>
inline void fatoora::BindingError::message_write(W& writeable) const {
    diplomat::capi::DiplomatWrite write = diplomat::WriteTrait<W>::Construct(writeable);
    fatoora::capi::fatoora_BindingError_message(this->AsFFI(),
        &write);
}

inline std::string fatoora::BindingError::details_json() const {
    std::string output;
    diplomat::capi::DiplomatWrite write = diplomat::WriteFromString(output);
    fatoora::capi::fatoora_BindingError_details_json(this->AsFFI(),
        &write);
    return output;
}
template<typename W>
inline void fatoora::BindingError::details_json_write(W& writeable) const {
    diplomat::capi::DiplomatWrite write = diplomat::WriteTrait<W>::Construct(writeable);
    fatoora::capi::fatoora_BindingError_details_json(this->AsFFI(),
        &write);
}

inline diplomat::maybe_null<std::unique_ptr<fatoora::ZatcaValidationReport>> fatoora::BindingError::issuance_report() const {
    auto result = fatoora::capi::fatoora_BindingError_issuance_report(this->AsFFI());
    return std::unique_ptr<fatoora::ZatcaValidationReport>(fatoora::ZatcaValidationReport::FromFFI(result));
}

inline size_t fatoora::BindingError::issuance_findings_len() const {
    auto result = fatoora::capi::fatoora_BindingError_issuance_findings_len(this->AsFFI());
    return result;
}

inline diplomat::maybe_null<std::unique_ptr<fatoora::ZatcaFinding>> fatoora::BindingError::issuance_finding(size_t index) const {
    auto result = fatoora::capi::fatoora_BindingError_issuance_finding(this->AsFFI(),
        index);
    return std::unique_ptr<fatoora::ZatcaFinding>(fatoora::ZatcaFinding::FromFFI(result));
}

inline std::optional<uint16_t> fatoora::BindingError::http_status() const {
    auto result = fatoora::capi::fatoora_BindingError_http_status(this->AsFFI());
    return result.is_ok ? std::optional<uint16_t>(result.ok) : std::nullopt;
}

inline bool fatoora::BindingError::is_transient() const {
    auto result = fatoora::capi::fatoora_BindingError_is_transient(this->AsFFI());
    return result;
}

inline bool fatoora::BindingError::is_unsent() const {
    auto result = fatoora::capi::fatoora_BindingError_is_unsent(this->AsFFI());
    return result;
}

inline bool fatoora::BindingError::should_resend_to_confirm() const {
    auto result = fatoora::capi::fatoora_BindingError_should_resend_to_confirm(this->AsFFI());
    return result;
}

inline bool fatoora::BindingError::is_clearance_disabled() const {
    auto result = fatoora::capi::fatoora_BindingError_is_clearance_disabled(this->AsFFI());
    return result;
}

inline std::optional<uint32_t> fatoora::BindingError::retry_after_seconds() const {
    auto result = fatoora::capi::fatoora_BindingError_retry_after_seconds(this->AsFFI());
    return result.is_ok ? std::optional<uint32_t>(result.ok) : std::nullopt;
}

inline std::optional<fatoora::InvoiceOutcome> fatoora::BindingError::outcome() const {
    auto result = fatoora::capi::fatoora_BindingError_outcome(this->AsFFI());
    return result.is_ok ? std::optional<fatoora::InvoiceOutcome>(fatoora::InvoiceOutcome::FromFFI(result.ok)) : std::nullopt;
}

inline const fatoora::capi::BindingError* fatoora::BindingError::AsFFI() const {
    return reinterpret_cast<const fatoora::capi::BindingError*>(this);
}

inline fatoora::capi::BindingError* fatoora::BindingError::AsFFI() {
    return reinterpret_cast<fatoora::capi::BindingError*>(this);
}

inline const fatoora::BindingError* fatoora::BindingError::FromFFI(const fatoora::capi::BindingError* ptr) {
    return reinterpret_cast<const fatoora::BindingError*>(ptr);
}

inline fatoora::BindingError* fatoora::BindingError::FromFFI(fatoora::capi::BindingError* ptr) {
    return reinterpret_cast<fatoora::BindingError*>(ptr);
}

inline void fatoora::BindingError::operator delete(void* ptr) {
    fatoora::capi::fatoora_BindingError_destroy(reinterpret_cast<fatoora::capi::BindingError*>(ptr));
}


#endif // fatoora_BindingError_HPP
