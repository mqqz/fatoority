#ifndef fatoora_ZatcaClient_D_HPP
#define fatoora_ZatcaClient_D_HPP

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <memory>
#include <functional>
#include <optional>
#include <cstdlib>
#include "../diplomat_runtime.hpp"

namespace fatoora {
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
} // namespace fatoora




namespace fatoora {
namespace capi {
    struct ZatcaClient;
} // namespace capi
} // namespace

namespace fatoora {
class ZatcaClient {
public:

  inline static diplomat::result<std::unique_ptr<fatoora::ZatcaClient>, std::unique_ptr<fatoora::BindingError>> new_(const fatoora::Config& config);

  /**
   * Create a client whose requests fail with a network error after
   * the given number of milliseconds. Zero is rejected.
   */
  inline static diplomat::result<std::unique_ptr<fatoora::ZatcaClient>, std::unique_ptr<fatoora::BindingError>> with_timeout(const fatoora::Config& config, uint32_t timeout_ms);

  inline diplomat::result<std::unique_ptr<fatoora::ComplianceCsid>, std::unique_ptr<fatoora::BindingError>> request_compliance_csid(const fatoora::Csr& csr, std::string_view otp) const;

  inline diplomat::result<std::unique_ptr<fatoora::ProductionCsid>, std::unique_ptr<fatoora::BindingError>> request_production_csid(const fatoora::ComplianceCsid& credentials) const;

  /**
   * Renew production credentials with a new CSR and one-time password.
   *
   * `accept_language` is the language of ZATCA's messages: `en`, the default, or `ar`, with
   * or without a region. Another value is an invalid input error.
   */
  inline diplomat::result<std::unique_ptr<fatoora::RenewalOutcome>, std::unique_ptr<fatoora::BindingError>> renew_csid(const fatoora::ProductionCsid& credentials, const fatoora::Csr& csr, std::string_view otp, std::optional<std::string_view> accept_language) const;

  inline diplomat::result<std::unique_ptr<fatoora::ValidationResponse>, std::unique_ptr<fatoora::BindingError>> check_invoice_compliance(const fatoora::SignedInvoice& invoice, const fatoora::ComplianceCsid& credentials) const;

  /**
   * Report a simplified invoice.
   *
   * `accept_language` is the language of ZATCA's messages: `en`, the default, or `ar`, with
   * or without a region. Another value is an invalid input error.
   */
  inline diplomat::result<std::unique_ptr<fatoora::ValidationResponse>, std::unique_ptr<fatoora::BindingError>> report_simplified_invoice(const fatoora::SignedInvoice& invoice, const fatoora::ProductionCsid& credentials, fatoora::ClearanceMode clearance_mode, std::optional<std::string_view> accept_language) const;

  /**
   * Clear a standard invoice, credit note or debit note.
   *
   * If ZATCA says that clearance is disabled, `BindingError::is_clearance_disabled` is
   * true for the error. Then pass the same invoice to `report_standard_invoice`. Only the
   * English message is recognised, so leave `accept_language` unset, or `en`.
   */
  inline diplomat::result<std::unique_ptr<fatoora::ValidationResponse>, std::unique_ptr<fatoora::BindingError>> clear_standard_invoice(const fatoora::SignedInvoice& invoice, const fatoora::ProductionCsid& credentials, fatoora::ClearanceMode clearance_mode, std::optional<std::string_view> accept_language) const;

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
  inline diplomat::result<std::unique_ptr<fatoora::ValidationResponse>, std::unique_ptr<fatoora::BindingError>> report_standard_invoice(const fatoora::SignedInvoice& invoice, const fatoora::ProductionCsid& credentials, std::optional<std::string_view> accept_language) const;

  /**
   * Send the request once and return the response before it is decoded, whatever its
   * status is. Store it, then pass it to `decode_response` of the request.
   */
  inline diplomat::result<std::unique_ptr<fatoora::HttpResponse>, std::unique_ptr<fatoora::BindingError>> send_invoice_request(const fatoora::InvoiceRequest& request) const;

  /**
   * Send the request once and return the response before it is decoded, whatever its
   * status is. Store it, then pass it to `decode_response` of the request.
   */
  inline diplomat::result<std::unique_ptr<fatoora::HttpResponse>, std::unique_ptr<fatoora::BindingError>> send_compliance_request(const fatoora::ComplianceRequest& request) const;

  /**
   * Send the request once and return the response before it is decoded, whatever its
   * status is. Store it, then pass it to `decode_response` of the request.
   */
  inline diplomat::result<std::unique_ptr<fatoora::HttpResponse>, std::unique_ptr<fatoora::BindingError>> send_production_request(const fatoora::ProductionRequest& request) const;

  /**
   * Send the request once and return the response before it is decoded, whatever its
   * status is. Store it, then pass it to `decode_response` of the request.
   */
  inline diplomat::result<std::unique_ptr<fatoora::HttpResponse>, std::unique_ptr<fatoora::BindingError>> send_renewal_request(const fatoora::RenewalRequest& request) const;

  inline diplomat::result<std::unique_ptr<fatoora::ComplianceRequest>, std::unique_ptr<fatoora::BindingError>> prepare_request_compliance_csid(const fatoora::Csr& csr, std::string_view otp) const;

  inline diplomat::result<std::unique_ptr<fatoora::ProductionRequest>, std::unique_ptr<fatoora::BindingError>> prepare_request_production_csid(const fatoora::ComplianceCsid& credentials) const;

  /**
   * Prepare the renewal of production credentials, to send it yourself.
   *
   * `accept_language` is the language of ZATCA's messages: `en`, the default, or `ar`, with
   * or without a region. Another value is an invalid input error.
   */
  inline diplomat::result<std::unique_ptr<fatoora::RenewalRequest>, std::unique_ptr<fatoora::BindingError>> prepare_renew_csid(const fatoora::ProductionCsid& credentials, const fatoora::Csr& csr, std::string_view otp, std::optional<std::string_view> accept_language) const;

  inline diplomat::result<std::unique_ptr<fatoora::InvoiceRequest>, std::unique_ptr<fatoora::BindingError>> prepare_check_invoice_compliance(const fatoora::SignedInvoice& invoice, const fatoora::ComplianceCsid& credentials) const;

  /**
   * Prepare the report of a simplified invoice, to send it yourself.
   *
   * `accept_language` is the language of ZATCA's messages: `en`, the default, or `ar`, with
   * or without a region. Another value is an invalid input error.
   */
  inline diplomat::result<std::unique_ptr<fatoora::InvoiceRequest>, std::unique_ptr<fatoora::BindingError>> prepare_report_simplified_invoice(const fatoora::SignedInvoice& invoice, const fatoora::ProductionCsid& credentials, fatoora::ClearanceMode clearance_mode, std::optional<std::string_view> accept_language) const;

  /**
   * Prepare the clearance of a standard invoice, to send it yourself. Leave
   * `accept_language` unset, or `en`: that clearance is disabled is only recognised in
   * English.
   */
  inline diplomat::result<std::unique_ptr<fatoora::InvoiceRequest>, std::unique_ptr<fatoora::BindingError>> prepare_clear_standard_invoice(const fatoora::SignedInvoice& invoice, const fatoora::ProductionCsid& credentials, fatoora::ClearanceMode clearance_mode, std::optional<std::string_view> accept_language) const;

  /**
   * Prepare the report of a standard invoice while ZATCA has disabled clearance, to send
   * it yourself. Use it only after the clearance of this invoice failed with an error for
   * which `BindingError::is_clearance_disabled` is true, and pass the same signed invoice.
   * HTTP 409 is an error here, although the invoice may already be reported.
   *
   * `accept_language` is the language of ZATCA's messages: `en`, the default, or `ar`, with
   * or without a region. Another value is an invalid input error.
   */
  inline diplomat::result<std::unique_ptr<fatoora::InvoiceRequest>, std::unique_ptr<fatoora::BindingError>> prepare_report_standard_invoice(const fatoora::SignedInvoice& invoice, const fatoora::ProductionCsid& credentials, std::optional<std::string_view> accept_language) const;

    inline const fatoora::capi::ZatcaClient* AsFFI() const;
    inline fatoora::capi::ZatcaClient* AsFFI();
    inline static const fatoora::ZatcaClient* FromFFI(const fatoora::capi::ZatcaClient* ptr);
    inline static fatoora::ZatcaClient* FromFFI(fatoora::capi::ZatcaClient* ptr);
    inline static void operator delete(void* ptr);
private:
    ZatcaClient() = delete;
    ZatcaClient(const fatoora::ZatcaClient&) = delete;
    ZatcaClient(fatoora::ZatcaClient&&) noexcept = delete;
    ZatcaClient operator=(const fatoora::ZatcaClient&) = delete;
    ZatcaClient operator=(fatoora::ZatcaClient&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // fatoora_ZatcaClient_D_HPP
