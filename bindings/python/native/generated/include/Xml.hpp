#ifndef _NATIVE_Xml_HPP
#define _NATIVE_Xml_HPP

#include "Xml.d.hpp"

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <memory>
#include <functional>
#include <optional>
#include <cstdlib>
#include "BindingError.hpp"
#include "Certificate.hpp"
#include "PendingXmlSignature.hpp"
#include "ZatcaValidationReport.hpp"
#include "diplomat_runtime.hpp"


namespace _native {
namespace capi {
    extern "C" {

    typedef struct fatoora_Xml_begin_signing_result {union {_native::capi::PendingXmlSignature* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_Xml_begin_signing_result;
    fatoora_Xml_begin_signing_result fatoora_Xml_begin_signing(_native::diplomat::capi::DiplomatStringView xml, const _native::capi::Certificate* certificate);

    typedef struct fatoora_Xml_begin_signing_at_result {union {_native::capi::PendingXmlSignature* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_Xml_begin_signing_at_result;
    fatoora_Xml_begin_signing_at_result fatoora_Xml_begin_signing_at(_native::diplomat::capi::DiplomatStringView xml, const _native::capi::Certificate* certificate, _native::diplomat::capi::DiplomatStringView signing_time);

    typedef struct fatoora_Xml_validate_zatca_result {union {_native::capi::ZatcaValidationReport* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_Xml_validate_zatca_result;
    fatoora_Xml_validate_zatca_result fatoora_Xml_validate_zatca(_native::diplomat::capi::DiplomatStringView xml, _native::diplomat::capi::OptionStringView options_json);

    typedef struct fatoora_Xml_validate_result {union {bool ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_Xml_validate_result;
    fatoora_Xml_validate_result fatoora_Xml_validate(_native::diplomat::capi::DiplomatStringView xml);

    typedef struct fatoora_Xml_compute_invoice_hash_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_Xml_compute_invoice_hash_result;
    fatoora_Xml_compute_invoice_hash_result fatoora_Xml_compute_invoice_hash(_native::diplomat::capi::DiplomatStringView xml, _native::diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_Xml_hash_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_Xml_hash_result;
    fatoora_Xml_hash_result fatoora_Xml_hash(_native::diplomat::capi::DiplomatStringView xml, _native::diplomat::capi::DiplomatWrite* write);

    void fatoora_Xml_destroy(Xml* self);

    } // extern "C"
} // namespace capi
} // namespace

inline _native::diplomat::result<std::unique_ptr<_native::PendingXmlSignature>, std::unique_ptr<_native::BindingError>> _native::Xml::begin_signing(std::string_view xml, const _native::Certificate& certificate) {
    auto result = _native::capi::fatoora_Xml_begin_signing({xml.data(), xml.size()},
        certificate.AsFFI());
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::PendingXmlSignature>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::PendingXmlSignature>>(std::unique_ptr<_native::PendingXmlSignature>(_native::PendingXmlSignature::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::PendingXmlSignature>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::unique_ptr<_native::PendingXmlSignature>, std::unique_ptr<_native::BindingError>> _native::Xml::begin_signing_at(std::string_view xml, const _native::Certificate& certificate, std::string_view signing_time) {
    auto result = _native::capi::fatoora_Xml_begin_signing_at({xml.data(), xml.size()},
        certificate.AsFFI(),
        {signing_time.data(), signing_time.size()});
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::PendingXmlSignature>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::PendingXmlSignature>>(std::unique_ptr<_native::PendingXmlSignature>(_native::PendingXmlSignature::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::PendingXmlSignature>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::unique_ptr<_native::ZatcaValidationReport>, std::unique_ptr<_native::BindingError>> _native::Xml::validate_zatca(std::string_view xml, std::optional<std::string_view> options_json) {
    auto result = _native::capi::fatoora_Xml_validate_zatca({xml.data(), xml.size()},
        options_json.has_value() ? (_native::diplomat::capi::OptionStringView{ { {options_json.value().data(), options_json.value().size()} }, true }) : (_native::diplomat::capi::OptionStringView{ {}, false }));
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::ZatcaValidationReport>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::ZatcaValidationReport>>(std::unique_ptr<_native::ZatcaValidationReport>(_native::ZatcaValidationReport::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::ZatcaValidationReport>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<bool, std::unique_ptr<_native::BindingError>> _native::Xml::validate(std::string_view xml) {
    auto result = _native::capi::fatoora_Xml_validate({xml.data(), xml.size()});
    return result.is_ok ? _native::diplomat::result<bool, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<bool>(result.ok)) : _native::diplomat::result<bool, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> _native::Xml::compute_invoice_hash(std::string_view xml) {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_Xml_compute_invoice_hash({xml.data(), xml.size()},
        &write);
    return result.is_ok ? _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::string>(std::move(output))) : _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}
template<typename W>
inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::Xml::compute_invoice_hash_write(std::string_view xml, W& writeable) {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_Xml_compute_invoice_hash({xml.data(), xml.size()},
        &write);
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> _native::Xml::hash(std::string_view xml) {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_Xml_hash({xml.data(), xml.size()},
        &write);
    return result.is_ok ? _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::string>(std::move(output))) : _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}
template<typename W>
inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::Xml::hash_write(std::string_view xml, W& writeable) {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_Xml_hash({xml.data(), xml.size()},
        &write);
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline const _native::capi::Xml* _native::Xml::AsFFI() const {
    return reinterpret_cast<const _native::capi::Xml*>(this);
}

inline _native::capi::Xml* _native::Xml::AsFFI() {
    return reinterpret_cast<_native::capi::Xml*>(this);
}

inline const _native::Xml* _native::Xml::FromFFI(const _native::capi::Xml* ptr) {
    return reinterpret_cast<const _native::Xml*>(ptr);
}

inline _native::Xml* _native::Xml::FromFFI(_native::capi::Xml* ptr) {
    return reinterpret_cast<_native::Xml*>(ptr);
}

inline void _native::Xml::operator delete(void* ptr) {
    _native::capi::fatoora_Xml_destroy(reinterpret_cast<_native::capi::Xml*>(ptr));
}


#endif // _NATIVE_Xml_HPP
