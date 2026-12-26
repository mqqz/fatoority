#ifndef _NATIVE_RenewalOutcome_HPP
#define _NATIVE_RenewalOutcome_HPP

#include "RenewalOutcome.d.hpp"

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <memory>
#include <functional>
#include <optional>
#include <cstdlib>
#include "BindingError.hpp"
#include "ComplianceCsid.hpp"
#include "Environment.hpp"
#include "ProductionCsid.hpp"
#include "diplomat_runtime.hpp"


namespace _native {
namespace capi {
    extern "C" {

    typedef struct fatoora_RenewalOutcome_decode_response_result {union {_native::capi::RenewalOutcome* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_RenewalOutcome_decode_response_result;
    fatoora_RenewalOutcome_decode_response_result fatoora_RenewalOutcome_decode_response(_native::capi::Environment environment, uint16_t status, _native::diplomat::capi::DiplomatU8View body);

    typedef struct fatoora_RenewalOutcome_compliance_csid_result {union {_native::capi::ComplianceCsid* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_RenewalOutcome_compliance_csid_result;
    fatoora_RenewalOutcome_compliance_csid_result fatoora_RenewalOutcome_compliance_csid(const _native::capi::RenewalOutcome* self);

    typedef struct fatoora_RenewalOutcome_production_csid_result {union {_native::capi::ProductionCsid* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_RenewalOutcome_production_csid_result;
    fatoora_RenewalOutcome_production_csid_result fatoora_RenewalOutcome_production_csid(const _native::capi::RenewalOutcome* self);

    void fatoora_RenewalOutcome_destroy(RenewalOutcome* self);

    } // extern "C"
} // namespace capi
} // namespace

inline _native::diplomat::result<std::unique_ptr<_native::RenewalOutcome>, std::unique_ptr<_native::BindingError>> _native::RenewalOutcome::decode_response(_native::Environment environment, uint16_t status, _native::diplomat::span<const uint8_t> body) {
    auto result = _native::capi::fatoora_RenewalOutcome_decode_response(environment.AsFFI(),
        status,
        {body.data(), body.size()});
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::RenewalOutcome>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::RenewalOutcome>>(std::unique_ptr<_native::RenewalOutcome>(_native::RenewalOutcome::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::RenewalOutcome>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<_native::diplomat::maybe_null<std::unique_ptr<_native::ComplianceCsid>>, std::unique_ptr<_native::BindingError>> _native::RenewalOutcome::compliance_csid() const {
    auto result = _native::capi::fatoora_RenewalOutcome_compliance_csid(this->AsFFI());
    return result.is_ok ? _native::diplomat::result<_native::diplomat::maybe_null<std::unique_ptr<_native::ComplianceCsid>>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<_native::diplomat::maybe_null<std::unique_ptr<_native::ComplianceCsid>>>(std::unique_ptr<_native::ComplianceCsid>(_native::ComplianceCsid::FromFFI(result.ok)))) : _native::diplomat::result<_native::diplomat::maybe_null<std::unique_ptr<_native::ComplianceCsid>>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<_native::diplomat::maybe_null<std::unique_ptr<_native::ProductionCsid>>, std::unique_ptr<_native::BindingError>> _native::RenewalOutcome::production_csid() const {
    auto result = _native::capi::fatoora_RenewalOutcome_production_csid(this->AsFFI());
    return result.is_ok ? _native::diplomat::result<_native::diplomat::maybe_null<std::unique_ptr<_native::ProductionCsid>>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<_native::diplomat::maybe_null<std::unique_ptr<_native::ProductionCsid>>>(std::unique_ptr<_native::ProductionCsid>(_native::ProductionCsid::FromFFI(result.ok)))) : _native::diplomat::result<_native::diplomat::maybe_null<std::unique_ptr<_native::ProductionCsid>>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline const _native::capi::RenewalOutcome* _native::RenewalOutcome::AsFFI() const {
    return reinterpret_cast<const _native::capi::RenewalOutcome*>(this);
}

inline _native::capi::RenewalOutcome* _native::RenewalOutcome::AsFFI() {
    return reinterpret_cast<_native::capi::RenewalOutcome*>(this);
}

inline const _native::RenewalOutcome* _native::RenewalOutcome::FromFFI(const _native::capi::RenewalOutcome* ptr) {
    return reinterpret_cast<const _native::RenewalOutcome*>(ptr);
}

inline _native::RenewalOutcome* _native::RenewalOutcome::FromFFI(_native::capi::RenewalOutcome* ptr) {
    return reinterpret_cast<_native::RenewalOutcome*>(ptr);
}

inline void _native::RenewalOutcome::operator delete(void* ptr) {
    _native::capi::fatoora_RenewalOutcome_destroy(reinterpret_cast<_native::capi::RenewalOutcome*>(ptr));
}


#endif // _NATIVE_RenewalOutcome_HPP
