#ifndef _NATIVE_IssuanceReport_HPP
#define _NATIVE_IssuanceReport_HPP

#include "IssuanceReport.d.hpp"

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <memory>
#include <functional>
#include <optional>
#include <cstdlib>
#include "BindingError.hpp"
#include "IssuanceOutcome.hpp"
#include "ZatcaFinding.hpp"
#include "ZatcaValidationReport.hpp"
#include "diplomat_runtime.hpp"


namespace _native {
namespace capi {
    extern "C" {

    _native::capi::IssuanceOutcome fatoora_IssuanceReport_outcome(const _native::capi::IssuanceReport* self);

    _native::capi::ZatcaValidationReport* fatoora_IssuanceReport_profile_report(const _native::capi::IssuanceReport* self);

    size_t fatoora_IssuanceReport_additional_findings_len(const _native::capi::IssuanceReport* self);

    typedef struct fatoora_IssuanceReport_additional_finding_result {union {_native::capi::ZatcaFinding* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_IssuanceReport_additional_finding_result;
    fatoora_IssuanceReport_additional_finding_result fatoora_IssuanceReport_additional_finding(const _native::capi::IssuanceReport* self, size_t index);

    typedef struct fatoora_IssuanceReport_to_json_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_IssuanceReport_to_json_result;
    fatoora_IssuanceReport_to_json_result fatoora_IssuanceReport_to_json(const _native::capi::IssuanceReport* self, _native::diplomat::capi::DiplomatWrite* write);

    void fatoora_IssuanceReport_destroy(IssuanceReport* self);

    } // extern "C"
} // namespace capi
} // namespace

inline _native::IssuanceOutcome _native::IssuanceReport::outcome() const {
    auto result = _native::capi::fatoora_IssuanceReport_outcome(this->AsFFI());
    return _native::IssuanceOutcome::FromFFI(result);
}

inline std::unique_ptr<_native::ZatcaValidationReport> _native::IssuanceReport::profile_report() const {
    auto result = _native::capi::fatoora_IssuanceReport_profile_report(this->AsFFI());
    return std::unique_ptr<_native::ZatcaValidationReport>(_native::ZatcaValidationReport::FromFFI(result));
}

inline size_t _native::IssuanceReport::additional_findings_len() const {
    auto result = _native::capi::fatoora_IssuanceReport_additional_findings_len(this->AsFFI());
    return result;
}

inline _native::diplomat::result<std::unique_ptr<_native::ZatcaFinding>, std::unique_ptr<_native::BindingError>> _native::IssuanceReport::additional_finding(size_t index) const {
    auto result = _native::capi::fatoora_IssuanceReport_additional_finding(this->AsFFI(),
        index);
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::ZatcaFinding>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::ZatcaFinding>>(std::unique_ptr<_native::ZatcaFinding>(_native::ZatcaFinding::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::ZatcaFinding>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> _native::IssuanceReport::to_json() const {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_IssuanceReport_to_json(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::string>(std::move(output))) : _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}
template<typename W>
inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::IssuanceReport::to_json_write(W& writeable) const {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_IssuanceReport_to_json(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline const _native::capi::IssuanceReport* _native::IssuanceReport::AsFFI() const {
    return reinterpret_cast<const _native::capi::IssuanceReport*>(this);
}

inline _native::capi::IssuanceReport* _native::IssuanceReport::AsFFI() {
    return reinterpret_cast<_native::capi::IssuanceReport*>(this);
}

inline const _native::IssuanceReport* _native::IssuanceReport::FromFFI(const _native::capi::IssuanceReport* ptr) {
    return reinterpret_cast<const _native::IssuanceReport*>(ptr);
}

inline _native::IssuanceReport* _native::IssuanceReport::FromFFI(_native::capi::IssuanceReport* ptr) {
    return reinterpret_cast<_native::IssuanceReport*>(ptr);
}

inline void _native::IssuanceReport::operator delete(void* ptr) {
    _native::capi::fatoora_IssuanceReport_destroy(reinterpret_cast<_native::capi::IssuanceReport*>(ptr));
}


#endif // _NATIVE_IssuanceReport_HPP
