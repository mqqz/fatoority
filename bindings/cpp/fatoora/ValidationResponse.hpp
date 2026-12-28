#ifndef fatoora_ValidationResponse_HPP
#define fatoora_ValidationResponse_HPP

#include "ValidationResponse.d.hpp"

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
#include "ClearanceStatus.hpp"
#include "ClearedInvoice.hpp"
#include "HttpResponse.hpp"
#include "InvoiceOperation.hpp"
#include "InvoiceOutcome.hpp"
#include "ReportingStatus.hpp"
#include "SignedInvoice.hpp"
#include "ValidationResults.hpp"


namespace fatoora {
namespace capi {
    extern "C" {

    typedef struct fatoora_ValidationResponse_decode_response_result {union {fatoora::capi::ValidationResponse* ok; fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_ValidationResponse_decode_response_result;
    fatoora_ValidationResponse_decode_response_result fatoora_ValidationResponse_decode_response(fatoora::capi::InvoiceOperation operation, uint16_t status, diplomat::capi::DiplomatU8View body);

    typedef struct fatoora_ValidationResponse_decode_http_response_result {union {fatoora::capi::ValidationResponse* ok; fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_ValidationResponse_decode_http_response_result;
    fatoora_ValidationResponse_decode_http_response_result fatoora_ValidationResponse_decode_http_response(fatoora::capi::InvoiceOperation operation, const fatoora::capi::HttpResponse* response);

    typedef struct fatoora_ValidationResponse_http_status_result {union {uint16_t ok; }; bool is_ok;} fatoora_ValidationResponse_http_status_result;
    fatoora_ValidationResponse_http_status_result fatoora_ValidationResponse_http_status(const fatoora::capi::ValidationResponse* self);

    fatoora::capi::InvoiceOutcome fatoora_ValidationResponse_outcome(const fatoora::capi::ValidationResponse* self);

    bool fatoora_ValidationResponse_should_resend_to_confirm(const fatoora::capi::ValidationResponse* self);

    typedef struct fatoora_ValidationResponse_ensure_accepted_result {union { fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_ValidationResponse_ensure_accepted_result;
    fatoora_ValidationResponse_ensure_accepted_result fatoora_ValidationResponse_ensure_accepted(const fatoora::capi::ValidationResponse* self);

    typedef struct fatoora_ValidationResponse_match_cleared_invoice_result {union {fatoora::capi::ClearedInvoice* ok; fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_ValidationResponse_match_cleared_invoice_result;
    fatoora_ValidationResponse_match_cleared_invoice_result fatoora_ValidationResponse_match_cleared_invoice(const fatoora::capi::ValidationResponse* self, const fatoora::capi::SignedInvoice* submitted);

    bool fatoora_ValidationResponse_cleared_invoice_xml_present(const fatoora::capi::ValidationResponse* self);

    typedef struct fatoora_ValidationResponse_cleared_invoice_xml_result {union { fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_ValidationResponse_cleared_invoice_xml_result;
    fatoora_ValidationResponse_cleared_invoice_xml_result fatoora_ValidationResponse_cleared_invoice_xml(const fatoora::capi::ValidationResponse* self, diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_ValidationResponse_validation_results_result {union {fatoora::capi::ValidationResults* ok; fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_ValidationResponse_validation_results_result;
    fatoora_ValidationResponse_validation_results_result fatoora_ValidationResponse_validation_results(const fatoora::capi::ValidationResponse* self);

    typedef struct fatoora_ValidationResponse_cleared_invoice_base64_result { bool is_ok;} fatoora_ValidationResponse_cleared_invoice_base64_result;
    fatoora_ValidationResponse_cleared_invoice_base64_result fatoora_ValidationResponse_cleared_invoice_base64(const fatoora::capi::ValidationResponse* self, diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_ValidationResponse_reporting_status_result {union {fatoora::capi::ReportingStatus ok; }; bool is_ok;} fatoora_ValidationResponse_reporting_status_result;
    fatoora_ValidationResponse_reporting_status_result fatoora_ValidationResponse_reporting_status(const fatoora::capi::ValidationResponse* self);

    typedef struct fatoora_ValidationResponse_reporting_status_raw_result { bool is_ok;} fatoora_ValidationResponse_reporting_status_raw_result;
    fatoora_ValidationResponse_reporting_status_raw_result fatoora_ValidationResponse_reporting_status_raw(const fatoora::capi::ValidationResponse* self, diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_ValidationResponse_clearance_status_result {union {fatoora::capi::ClearanceStatus ok; }; bool is_ok;} fatoora_ValidationResponse_clearance_status_result;
    fatoora_ValidationResponse_clearance_status_result fatoora_ValidationResponse_clearance_status(const fatoora::capi::ValidationResponse* self);

    typedef struct fatoora_ValidationResponse_clearance_status_raw_result { bool is_ok;} fatoora_ValidationResponse_clearance_status_raw_result;
    fatoora_ValidationResponse_clearance_status_raw_result fatoora_ValidationResponse_clearance_status_raw(const fatoora::capi::ValidationResponse* self, diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_ValidationResponse_qr_seller_status_result { bool is_ok;} fatoora_ValidationResponse_qr_seller_status_result;
    fatoora_ValidationResponse_qr_seller_status_result fatoora_ValidationResponse_qr_seller_status(const fatoora::capi::ValidationResponse* self, diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_ValidationResponse_qr_buyer_status_result { bool is_ok;} fatoora_ValidationResponse_qr_buyer_status_result;
    fatoora_ValidationResponse_qr_buyer_status_result fatoora_ValidationResponse_qr_buyer_status(const fatoora::capi::ValidationResponse* self, diplomat::capi::DiplomatWrite* write);

    void fatoora_ValidationResponse_destroy(ValidationResponse* self);

    } // extern "C"
} // namespace capi
} // namespace

inline diplomat::result<std::unique_ptr<fatoora::ValidationResponse>, std::unique_ptr<fatoora::BindingError>> fatoora::ValidationResponse::decode_response(fatoora::InvoiceOperation operation, uint16_t status, diplomat::span<const uint8_t> body) {
    auto result = fatoora::capi::fatoora_ValidationResponse_decode_response(operation.AsFFI(),
        status,
        {body.data(), body.size()});
    return result.is_ok ? diplomat::result<std::unique_ptr<fatoora::ValidationResponse>, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::unique_ptr<fatoora::ValidationResponse>>(std::unique_ptr<fatoora::ValidationResponse>(fatoora::ValidationResponse::FromFFI(result.ok)))) : diplomat::result<std::unique_ptr<fatoora::ValidationResponse>, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::unique_ptr<fatoora::ValidationResponse>, std::unique_ptr<fatoora::BindingError>> fatoora::ValidationResponse::decode_http_response(fatoora::InvoiceOperation operation, const fatoora::HttpResponse& response) {
    auto result = fatoora::capi::fatoora_ValidationResponse_decode_http_response(operation.AsFFI(),
        response.AsFFI());
    return result.is_ok ? diplomat::result<std::unique_ptr<fatoora::ValidationResponse>, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::unique_ptr<fatoora::ValidationResponse>>(std::unique_ptr<fatoora::ValidationResponse>(fatoora::ValidationResponse::FromFFI(result.ok)))) : diplomat::result<std::unique_ptr<fatoora::ValidationResponse>, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline std::optional<uint16_t> fatoora::ValidationResponse::http_status() const {
    auto result = fatoora::capi::fatoora_ValidationResponse_http_status(this->AsFFI());
    return result.is_ok ? std::optional<uint16_t>(result.ok) : std::nullopt;
}

inline fatoora::InvoiceOutcome fatoora::ValidationResponse::outcome() const {
    auto result = fatoora::capi::fatoora_ValidationResponse_outcome(this->AsFFI());
    return fatoora::InvoiceOutcome::FromFFI(result);
}

inline bool fatoora::ValidationResponse::should_resend_to_confirm() const {
    auto result = fatoora::capi::fatoora_ValidationResponse_should_resend_to_confirm(this->AsFFI());
    return result;
}

inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> fatoora::ValidationResponse::ensure_accepted() const {
    auto result = fatoora::capi::fatoora_ValidationResponse_ensure_accepted(this->AsFFI());
    return result.is_ok ? diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::monostate>()) : diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<diplomat::maybe_null<std::unique_ptr<fatoora::ClearedInvoice>>, std::unique_ptr<fatoora::BindingError>> fatoora::ValidationResponse::match_cleared_invoice(const fatoora::SignedInvoice& submitted) const {
    auto result = fatoora::capi::fatoora_ValidationResponse_match_cleared_invoice(this->AsFFI(),
        submitted.AsFFI());
    return result.is_ok ? diplomat::result<diplomat::maybe_null<std::unique_ptr<fatoora::ClearedInvoice>>, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<diplomat::maybe_null<std::unique_ptr<fatoora::ClearedInvoice>>>(std::unique_ptr<fatoora::ClearedInvoice>(fatoora::ClearedInvoice::FromFFI(result.ok)))) : diplomat::result<diplomat::maybe_null<std::unique_ptr<fatoora::ClearedInvoice>>, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline bool fatoora::ValidationResponse::cleared_invoice_xml_present() const {
    auto result = fatoora::capi::fatoora_ValidationResponse_cleared_invoice_xml_present(this->AsFFI());
    return result;
}

inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> fatoora::ValidationResponse::cleared_invoice_xml() const {
    std::string output;
    diplomat::capi::DiplomatWrite write = diplomat::WriteFromString(output);
    auto result = fatoora::capi::fatoora_ValidationResponse_cleared_invoice_xml(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::string>(std::move(output))) : diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}
template<typename W>
inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> fatoora::ValidationResponse::cleared_invoice_xml_write(W& writeable) const {
    diplomat::capi::DiplomatWrite write = diplomat::WriteTrait<W>::Construct(writeable);
    auto result = fatoora::capi::fatoora_ValidationResponse_cleared_invoice_xml(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::monostate>()) : diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::unique_ptr<fatoora::ValidationResults>, std::unique_ptr<fatoora::BindingError>> fatoora::ValidationResponse::validation_results() const {
    auto result = fatoora::capi::fatoora_ValidationResponse_validation_results(this->AsFFI());
    return result.is_ok ? diplomat::result<std::unique_ptr<fatoora::ValidationResults>, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::unique_ptr<fatoora::ValidationResults>>(std::unique_ptr<fatoora::ValidationResults>(fatoora::ValidationResults::FromFFI(result.ok)))) : diplomat::result<std::unique_ptr<fatoora::ValidationResults>, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline std::optional<std::string> fatoora::ValidationResponse::cleared_invoice_base64() const {
    std::string output;
    diplomat::capi::DiplomatWrite write = diplomat::WriteFromString(output);
    auto result = fatoora::capi::fatoora_ValidationResponse_cleared_invoice_base64(this->AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> fatoora::ValidationResponse::cleared_invoice_base64_write(W& writeable) const {
    diplomat::capi::DiplomatWrite write = diplomat::WriteTrait<W>::Construct(writeable);
    auto result = fatoora::capi::fatoora_ValidationResponse_cleared_invoice_base64(this->AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>(std::monostate()) : std::nullopt;
}

inline std::optional<fatoora::ReportingStatus> fatoora::ValidationResponse::reporting_status() const {
    auto result = fatoora::capi::fatoora_ValidationResponse_reporting_status(this->AsFFI());
    return result.is_ok ? std::optional<fatoora::ReportingStatus>(fatoora::ReportingStatus::FromFFI(result.ok)) : std::nullopt;
}

inline std::optional<std::string> fatoora::ValidationResponse::reporting_status_raw() const {
    std::string output;
    diplomat::capi::DiplomatWrite write = diplomat::WriteFromString(output);
    auto result = fatoora::capi::fatoora_ValidationResponse_reporting_status_raw(this->AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> fatoora::ValidationResponse::reporting_status_raw_write(W& writeable) const {
    diplomat::capi::DiplomatWrite write = diplomat::WriteTrait<W>::Construct(writeable);
    auto result = fatoora::capi::fatoora_ValidationResponse_reporting_status_raw(this->AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>(std::monostate()) : std::nullopt;
}

inline std::optional<fatoora::ClearanceStatus> fatoora::ValidationResponse::clearance_status() const {
    auto result = fatoora::capi::fatoora_ValidationResponse_clearance_status(this->AsFFI());
    return result.is_ok ? std::optional<fatoora::ClearanceStatus>(fatoora::ClearanceStatus::FromFFI(result.ok)) : std::nullopt;
}

inline std::optional<std::string> fatoora::ValidationResponse::clearance_status_raw() const {
    std::string output;
    diplomat::capi::DiplomatWrite write = diplomat::WriteFromString(output);
    auto result = fatoora::capi::fatoora_ValidationResponse_clearance_status_raw(this->AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> fatoora::ValidationResponse::clearance_status_raw_write(W& writeable) const {
    diplomat::capi::DiplomatWrite write = diplomat::WriteTrait<W>::Construct(writeable);
    auto result = fatoora::capi::fatoora_ValidationResponse_clearance_status_raw(this->AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>(std::monostate()) : std::nullopt;
}

inline std::optional<std::string> fatoora::ValidationResponse::qr_seller_status() const {
    std::string output;
    diplomat::capi::DiplomatWrite write = diplomat::WriteFromString(output);
    auto result = fatoora::capi::fatoora_ValidationResponse_qr_seller_status(this->AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> fatoora::ValidationResponse::qr_seller_status_write(W& writeable) const {
    diplomat::capi::DiplomatWrite write = diplomat::WriteTrait<W>::Construct(writeable);
    auto result = fatoora::capi::fatoora_ValidationResponse_qr_seller_status(this->AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>(std::monostate()) : std::nullopt;
}

inline std::optional<std::string> fatoora::ValidationResponse::qr_buyer_status() const {
    std::string output;
    diplomat::capi::DiplomatWrite write = diplomat::WriteFromString(output);
    auto result = fatoora::capi::fatoora_ValidationResponse_qr_buyer_status(this->AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> fatoora::ValidationResponse::qr_buyer_status_write(W& writeable) const {
    diplomat::capi::DiplomatWrite write = diplomat::WriteTrait<W>::Construct(writeable);
    auto result = fatoora::capi::fatoora_ValidationResponse_qr_buyer_status(this->AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>(std::monostate()) : std::nullopt;
}

inline const fatoora::capi::ValidationResponse* fatoora::ValidationResponse::AsFFI() const {
    return reinterpret_cast<const fatoora::capi::ValidationResponse*>(this);
}

inline fatoora::capi::ValidationResponse* fatoora::ValidationResponse::AsFFI() {
    return reinterpret_cast<fatoora::capi::ValidationResponse*>(this);
}

inline const fatoora::ValidationResponse* fatoora::ValidationResponse::FromFFI(const fatoora::capi::ValidationResponse* ptr) {
    return reinterpret_cast<const fatoora::ValidationResponse*>(ptr);
}

inline fatoora::ValidationResponse* fatoora::ValidationResponse::FromFFI(fatoora::capi::ValidationResponse* ptr) {
    return reinterpret_cast<fatoora::ValidationResponse*>(ptr);
}

inline void fatoora::ValidationResponse::operator delete(void* ptr) {
    fatoora::capi::fatoora_ValidationResponse_destroy(reinterpret_cast<fatoora::capi::ValidationResponse*>(ptr));
}


#endif // fatoora_ValidationResponse_HPP
