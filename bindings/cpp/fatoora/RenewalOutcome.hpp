#ifndef fatoora_RenewalOutcome_HPP
#define fatoora_RenewalOutcome_HPP

#include "RenewalOutcome.d.hpp"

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
#include "ComplianceCsid.hpp"
#include "Environment.hpp"
#include "ProductionCsid.hpp"


namespace fatoora {
namespace capi {
    extern "C" {

    typedef struct fatoora_RenewalOutcome_decode_response_result {union {fatoora::capi::RenewalOutcome* ok; fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_RenewalOutcome_decode_response_result;
    fatoora_RenewalOutcome_decode_response_result fatoora_RenewalOutcome_decode_response(fatoora::capi::Environment environment, uint16_t status, diplomat::capi::DiplomatU8View body);

    typedef struct fatoora_RenewalOutcome_compliance_csid_result {union {fatoora::capi::ComplianceCsid* ok; fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_RenewalOutcome_compliance_csid_result;
    fatoora_RenewalOutcome_compliance_csid_result fatoora_RenewalOutcome_compliance_csid(const fatoora::capi::RenewalOutcome* self);

    typedef struct fatoora_RenewalOutcome_production_csid_result {union {fatoora::capi::ProductionCsid* ok; fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_RenewalOutcome_production_csid_result;
    fatoora_RenewalOutcome_production_csid_result fatoora_RenewalOutcome_production_csid(const fatoora::capi::RenewalOutcome* self);

    void fatoora_RenewalOutcome_destroy(RenewalOutcome* self);

    } // extern "C"
} // namespace capi
} // namespace

inline diplomat::result<std::unique_ptr<fatoora::RenewalOutcome>, std::unique_ptr<fatoora::BindingError>> fatoora::RenewalOutcome::decode_response(fatoora::Environment environment, uint16_t status, diplomat::span<const uint8_t> body) {
    auto result = fatoora::capi::fatoora_RenewalOutcome_decode_response(environment.AsFFI(),
        status,
        {body.data(), body.size()});
    return result.is_ok ? diplomat::result<std::unique_ptr<fatoora::RenewalOutcome>, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::unique_ptr<fatoora::RenewalOutcome>>(std::unique_ptr<fatoora::RenewalOutcome>(fatoora::RenewalOutcome::FromFFI(result.ok)))) : diplomat::result<std::unique_ptr<fatoora::RenewalOutcome>, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<diplomat::maybe_null<std::unique_ptr<fatoora::ComplianceCsid>>, std::unique_ptr<fatoora::BindingError>> fatoora::RenewalOutcome::compliance_csid() const {
    auto result = fatoora::capi::fatoora_RenewalOutcome_compliance_csid(this->AsFFI());
    return result.is_ok ? diplomat::result<diplomat::maybe_null<std::unique_ptr<fatoora::ComplianceCsid>>, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<diplomat::maybe_null<std::unique_ptr<fatoora::ComplianceCsid>>>(std::unique_ptr<fatoora::ComplianceCsid>(fatoora::ComplianceCsid::FromFFI(result.ok)))) : diplomat::result<diplomat::maybe_null<std::unique_ptr<fatoora::ComplianceCsid>>, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<diplomat::maybe_null<std::unique_ptr<fatoora::ProductionCsid>>, std::unique_ptr<fatoora::BindingError>> fatoora::RenewalOutcome::production_csid() const {
    auto result = fatoora::capi::fatoora_RenewalOutcome_production_csid(this->AsFFI());
    return result.is_ok ? diplomat::result<diplomat::maybe_null<std::unique_ptr<fatoora::ProductionCsid>>, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<diplomat::maybe_null<std::unique_ptr<fatoora::ProductionCsid>>>(std::unique_ptr<fatoora::ProductionCsid>(fatoora::ProductionCsid::FromFFI(result.ok)))) : diplomat::result<diplomat::maybe_null<std::unique_ptr<fatoora::ProductionCsid>>, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline const fatoora::capi::RenewalOutcome* fatoora::RenewalOutcome::AsFFI() const {
    return reinterpret_cast<const fatoora::capi::RenewalOutcome*>(this);
}

inline fatoora::capi::RenewalOutcome* fatoora::RenewalOutcome::AsFFI() {
    return reinterpret_cast<fatoora::capi::RenewalOutcome*>(this);
}

inline const fatoora::RenewalOutcome* fatoora::RenewalOutcome::FromFFI(const fatoora::capi::RenewalOutcome* ptr) {
    return reinterpret_cast<const fatoora::RenewalOutcome*>(ptr);
}

inline fatoora::RenewalOutcome* fatoora::RenewalOutcome::FromFFI(fatoora::capi::RenewalOutcome* ptr) {
    return reinterpret_cast<fatoora::RenewalOutcome*>(ptr);
}

inline void fatoora::RenewalOutcome::operator delete(void* ptr) {
    fatoora::capi::fatoora_RenewalOutcome_destroy(reinterpret_cast<fatoora::capi::RenewalOutcome*>(ptr));
}


#endif // fatoora_RenewalOutcome_HPP
