#ifndef _NATIVE_ZatcaClient_D_HPP
#define _NATIVE_ZatcaClient_D_HPP

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <memory>
#include <functional>
#include <optional>
#include <cstdlib>
#include "diplomat_runtime.hpp"
namespace _native {
namespace capi { struct BindingError; }
class BindingError;
namespace capi { struct ComplianceCsid; }
class ComplianceCsid;
namespace capi { struct ComplianceRequest; }
class ComplianceRequest;
namespace capi { struct Config; }
class Config;
namespace capi { struct Csr; }
class Csr;
namespace capi { struct HttpResponse; }
class HttpResponse;
namespace capi { struct InvoiceRequest; }
class InvoiceRequest;
namespace capi { struct ProductionCsid; }
class ProductionCsid;
namespace capi { struct ProductionRequest; }
class ProductionRequest;
namespace capi { struct RenewalOutcome; }
class RenewalOutcome;
namespace capi { struct RenewalRequest; }
class RenewalRequest;
namespace capi { struct SignedInvoice; }
class SignedInvoice;
namespace capi { struct ValidationResponse; }
class ValidationResponse;
namespace capi { struct ZatcaClient; }
class ZatcaClient;
class ClearanceMode;
} // namespace _native



namespace _native {
namespace capi {
    struct ZatcaClient;
} // namespace capi
} // namespace

namespace _native {
class ZatcaClient {
public:

  inline static _native::diplomat::result<std::unique_ptr<_native::ZatcaClient>, std::unique_ptr<_native::BindingError>> new_(const _native::Config& config);

  /**
   * Create a client whose requests fail with a network error after
   * the given number of milliseconds. Zero is rejected.
   */
  inline static _native::diplomat::result<std::unique_ptr<_native::ZatcaClient>, std::unique_ptr<_native::BindingError>> with_timeout(const _native::Config& config, uint32_t timeout_ms);

  inline uint32_t timeout_ms() const;

  inline uint32_t connect_timeout_ms() const;

  inline uint32_t max_response_bytes() const;

  inline _native::diplomat::result<std::unique_ptr<_native::ComplianceCsid>, std::unique_ptr<_native::BindingError>> request_compliance_csid(const _native::Csr& csr, std::string_view otp) const;

  inline _native::diplomat::result<std::unique_ptr<_native::ProductionCsid>, std::unique_ptr<_native::BindingError>> request_production_csid(const _native::ComplianceCsid& credentials) const;

  /**
   * Renew production credentials with a new CSR and one-time password.
   *
   * `accept_language` is the language of ZATCA's messages: `en`, the default, or `ar`, with
   * or without a region. Another value is an invalid input error.
   */
  inline _native::diplomat::result<std::unique_ptr<_native::RenewalOutcome>, std::unique_ptr<_native::BindingError>> renew_csid(const _native::ProductionCsid& credentials, const _native::Csr& csr, std::string_view otp, std::optional<std::string_view> accept_language) const;

  inline _native::diplomat::result<std::unique_ptr<_native::ValidationResponse>, std::unique_ptr<_native::BindingError>> check_invoice_compliance(const _native::SignedInvoice& invoice, const _native::ComplianceCsid& credentials) const;

  /**
   * Report a simplified invoice.
   *
   * `accept_language` is the language of ZATCA's messages: `en`, the default, or `ar`, with
   * or without a region. Another value is an invalid input error.
   */
  inline _native::diplomat::result<std::unique_ptr<_native::ValidationResponse>, std::unique_ptr<_native::BindingError>> report_simplified_invoice(const _native::SignedInvoice& invoice, const _native::ProductionCsid& credentials, _native::ClearanceMode clearance_mode, std::optional<std::string_view> accept_language) const;

  /**
   * Clear a standard invoice, credit note or debit note.
   *
   * If ZATCA says that clearance is disabled, `BindingError::is_clearance_disabled` is
   * true for the error. Then pass the same invoice to `report_standard_invoice`. Only the
   * English message is recognised, so leave `accept_language` unset, or `en`.
   */
  inline _native::diplomat::result<std::unique_ptr<_native::ValidationResponse>, std::unique_ptr<_native::BindingError>> clear_standard_invoice(const _native::SignedInvoice& invoice, const _native::ProductionCsid& credentials, _native::ClearanceMode clearance_mode, std::optional<std::string_view> accept_language) const;

  /**
   * Report a standard invoice, credit note or debit note while ZATCA has disabled
   * clearance. The response has no cleared invoice.
   *
   * Use it only after `clear_standard_invoice` failed for this invoice with an error for
   * which `BindingError::is_clearance_disabled` is true, and pass the same signed invoice.
   * HTTP 409 is an error here: ZATCA describes it as a duplicate only for simplified
   * invoices. The invoice may already be reported, so read the message.
   *
   * `accept_language` is the language of ZATCA's messages: `en`, the default, or `ar`, with
   * or without a region. Another value is an invalid input error.
   */
  inline _native::diplomat::result<std::unique_ptr<_native::ValidationResponse>, std::unique_ptr<_native::BindingError>> report_standard_invoice(const _native::SignedInvoice& invoice, const _native::ProductionCsid& credentials, std::optional<std::string_view> accept_language) const;

  /**
   * Send the request once and return the response before it is decoded, whatever its
   * status is. Store it, then pass it to `decode_response` of the request.
   */
  inline _native::diplomat::result<std::unique_ptr<_native::HttpResponse>, std::unique_ptr<_native::BindingError>> send_invoice_request(const _native::InvoiceRequest& request) const;

  /**
   * Send the request once and return the response before it is decoded, whatever its
   * status is. Store it, then pass it to `decode_response` of the request.
   */
  inline _native::diplomat::result<std::unique_ptr<_native::HttpResponse>, std::unique_ptr<_native::BindingError>> send_compliance_request(const _native::ComplianceRequest& request) const;

  /**
   * Send the request once and return the response before it is decoded, whatever its
   * status is. Store it, then pass it to `decode_response` of the request.
   */
  inline _native::diplomat::result<std::unique_ptr<_native::HttpResponse>, std::unique_ptr<_native::BindingError>> send_production_request(const _native::ProductionRequest& request) const;

  /**
   * Send the request once and return the response before it is decoded, whatever its
   * status is. Store it, then pass it to `decode_response` of the request.
   */
  inline _native::diplomat::result<std::unique_ptr<_native::HttpResponse>, std::unique_ptr<_native::BindingError>> send_renewal_request(const _native::RenewalRequest& request) const;

  /**
   * Refuse a request that a client with another endpoint prepared, for the languages
   * that send the requests themselves.
   */
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> ensure_endpoint(std::string_view endpoint) const;

  inline _native::diplomat::result<std::unique_ptr<_native::ComplianceRequest>, std::unique_ptr<_native::BindingError>> prepare_request_compliance_csid(const _native::Csr& csr, std::string_view otp) const;

  inline _native::diplomat::result<std::unique_ptr<_native::ProductionRequest>, std::unique_ptr<_native::BindingError>> prepare_request_production_csid(const _native::ComplianceCsid& credentials) const;

  /**
   * Prepare the renewal of production credentials, to send it yourself.
   *
   * `accept_language` is the language of ZATCA's messages: `en`, the default, or `ar`, with
   * or without a region. Another value is an invalid input error.
   */
  inline _native::diplomat::result<std::unique_ptr<_native::RenewalRequest>, std::unique_ptr<_native::BindingError>> prepare_renew_csid(const _native::ProductionCsid& credentials, const _native::Csr& csr, std::string_view otp, std::optional<std::string_view> accept_language) const;

  inline _native::diplomat::result<std::unique_ptr<_native::InvoiceRequest>, std::unique_ptr<_native::BindingError>> prepare_check_invoice_compliance(const _native::SignedInvoice& invoice, const _native::ComplianceCsid& credentials) const;

  /**
   * Prepare the report of a simplified invoice, to send it yourself.
   *
   * `accept_language` is the language of ZATCA's messages: `en`, the default, or `ar`, with
   * or without a region. Another value is an invalid input error.
   */
  inline _native::diplomat::result<std::unique_ptr<_native::InvoiceRequest>, std::unique_ptr<_native::BindingError>> prepare_report_simplified_invoice(const _native::SignedInvoice& invoice, const _native::ProductionCsid& credentials, _native::ClearanceMode clearance_mode, std::optional<std::string_view> accept_language) const;

  /**
   * Prepare the clearance of a standard invoice, to send it yourself. Leave
   * `accept_language` unset, or `en`: that clearance is disabled is only recognised in
   * English.
   */
  inline _native::diplomat::result<std::unique_ptr<_native::InvoiceRequest>, std::unique_ptr<_native::BindingError>> prepare_clear_standard_invoice(const _native::SignedInvoice& invoice, const _native::ProductionCsid& credentials, _native::ClearanceMode clearance_mode, std::optional<std::string_view> accept_language) const;

  /**
   * Prepare the report of a standard invoice while ZATCA has disabled clearance, to send
   * it yourself. Use it only after the clearance of this invoice failed with an error for
   * which `BindingError::is_clearance_disabled` is true, and pass the same signed invoice.
   * HTTP 409 is an error here, although the invoice may already be reported.
   *
   * `accept_language` is the language of ZATCA's messages: `en`, the default, or `ar`, with
   * or without a region. Another value is an invalid input error.
   */
  inline _native::diplomat::result<std::unique_ptr<_native::InvoiceRequest>, std::unique_ptr<_native::BindingError>> prepare_report_standard_invoice(const _native::SignedInvoice& invoice, const _native::ProductionCsid& credentials, std::optional<std::string_view> accept_language) const;

    inline const _native::capi::ZatcaClient* AsFFI() const;
    inline _native::capi::ZatcaClient* AsFFI();
    inline static const _native::ZatcaClient* FromFFI(const _native::capi::ZatcaClient* ptr);
    inline static _native::ZatcaClient* FromFFI(_native::capi::ZatcaClient* ptr);
    inline static void operator delete(void* ptr);
private:
    ZatcaClient() = delete;
    ZatcaClient(const _native::ZatcaClient&) = delete;
    ZatcaClient(_native::ZatcaClient&&) noexcept = delete;
    ZatcaClient operator=(const _native::ZatcaClient&) = delete;
    ZatcaClient operator=(_native::ZatcaClient&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // _NATIVE_ZatcaClient_D_HPP
