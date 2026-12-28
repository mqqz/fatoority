#ifndef fatoora_IssuanceReport_HPP
#define fatoora_IssuanceReport_HPP

#include "IssuanceReport.d.hpp"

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
#include "IssuanceOutcome.hpp"
#include "ZatcaFinding.hpp"
#include "ZatcaValidationReport.hpp"


namespace fatoora {
namespace capi {
    extern "C" {

    fatoora::capi::IssuanceOutcome fatoora_IssuanceReport_outcome(const fatoora::capi::IssuanceReport* self);

    fatoora::capi::ZatcaValidationReport* fatoora_IssuanceReport_profile_report(const fatoora::capi::IssuanceReport* self);

    size_t fatoora_IssuanceReport_additional_findings_len(const fatoora::capi::IssuanceReport* self);

    typedef struct fatoora_IssuanceReport_additional_finding_result {union {fatoora::capi::ZatcaFinding* ok; fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_IssuanceReport_additional_finding_result;
    fatoora_IssuanceReport_additional_finding_result fatoora_IssuanceReport_additional_finding(const fatoora::capi::IssuanceReport* self, size_t index);

    typedef struct fatoora_IssuanceReport_to_json_result {union { fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_IssuanceReport_to_json_result;
    fatoora_IssuanceReport_to_json_result fatoora_IssuanceReport_to_json(const fatoora::capi::IssuanceReport* self, diplomat::capi::DiplomatWrite* write);

    void fatoora_IssuanceReport_destroy(IssuanceReport* self);

    } // extern "C"
} // namespace capi
} // namespace

inline fatoora::IssuanceOutcome fatoora::IssuanceReport::outcome() const {
    auto result = fatoora::capi::fatoora_IssuanceReport_outcome(this->AsFFI());
    return fatoora::IssuanceOutcome::FromFFI(result);
}

inline std::unique_ptr<fatoora::ZatcaValidationReport> fatoora::IssuanceReport::profile_report() const {
    auto result = fatoora::capi::fatoora_IssuanceReport_profile_report(this->AsFFI());
    return std::unique_ptr<fatoora::ZatcaValidationReport>(fatoora::ZatcaValidationReport::FromFFI(result));
}

inline size_t fatoora::IssuanceReport::additional_findings_len() const {
    auto result = fatoora::capi::fatoora_IssuanceReport_additional_findings_len(this->AsFFI());
    return result;
}

inline diplomat::result<std::unique_ptr<fatoora::ZatcaFinding>, std::unique_ptr<fatoora::BindingError>> fatoora::IssuanceReport::additional_finding(size_t index) const {
    auto result = fatoora::capi::fatoora_IssuanceReport_additional_finding(this->AsFFI(),
        index);
    return result.is_ok ? diplomat::result<std::unique_ptr<fatoora::ZatcaFinding>, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::unique_ptr<fatoora::ZatcaFinding>>(std::unique_ptr<fatoora::ZatcaFinding>(fatoora::ZatcaFinding::FromFFI(result.ok)))) : diplomat::result<std::unique_ptr<fatoora::ZatcaFinding>, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> fatoora::IssuanceReport::to_json() const {
    std::string output;
    diplomat::capi::DiplomatWrite write = diplomat::WriteFromString(output);
    auto result = fatoora::capi::fatoora_IssuanceReport_to_json(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::string>(std::move(output))) : diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}
template<typename W>
inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> fatoora::IssuanceReport::to_json_write(W& writeable) const {
    diplomat::capi::DiplomatWrite write = diplomat::WriteTrait<W>::Construct(writeable);
    auto result = fatoora::capi::fatoora_IssuanceReport_to_json(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::monostate>()) : diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline const fatoora::capi::IssuanceReport* fatoora::IssuanceReport::AsFFI() const {
    return reinterpret_cast<const fatoora::capi::IssuanceReport*>(this);
}

inline fatoora::capi::IssuanceReport* fatoora::IssuanceReport::AsFFI() {
    return reinterpret_cast<fatoora::capi::IssuanceReport*>(this);
}

inline const fatoora::IssuanceReport* fatoora::IssuanceReport::FromFFI(const fatoora::capi::IssuanceReport* ptr) {
    return reinterpret_cast<const fatoora::IssuanceReport*>(ptr);
}

inline fatoora::IssuanceReport* fatoora::IssuanceReport::FromFFI(fatoora::capi::IssuanceReport* ptr) {
    return reinterpret_cast<fatoora::IssuanceReport*>(ptr);
}

inline void fatoora::IssuanceReport::operator delete(void* ptr) {
    fatoora::capi::fatoora_IssuanceReport_destroy(reinterpret_cast<fatoora::capi::IssuanceReport*>(ptr));
}


#endif // fatoora_IssuanceReport_HPP
