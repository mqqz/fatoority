#ifndef _NATIVE_ValidationResponse_D_HPP
#define _NATIVE_ValidationResponse_D_HPP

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
namespace capi { struct ClearedInvoice; }
class ClearedInvoice;
namespace capi { struct HttpResponse; }
class HttpResponse;
namespace capi { struct SignedInvoice; }
class SignedInvoice;
namespace capi { struct ValidationResponse; }
class ValidationResponse;
namespace capi { struct ValidationResults; }
class ValidationResults;
class ClearanceStatus;
class InvoiceOperation;
class InvoiceOutcome;
class ReportingStatus;
} // namespace _native



namespace _native {
namespace capi {
    struct ValidationResponse;
} // namespace capi
} // namespace

namespace _native {
class ValidationResponse {
public:

  /**
   * Decode the response to `operation` from its HTTP status and body, for example
   * one stored before a restart. The result is the same as from the client or the
   * prepared request. A status or operation inside the body is ignored. The body has to
   * be complete.
   */
  inline static _native::diplomat::result<std::unique_ptr<_native::ValidationResponse>, std::unique_ptr<_native::BindingError>> decode_response(_native::InvoiceOperation operation, uint16_t status, _native::diplomat::span<const uint8_t> body);

  /**
   * Decode the response to `operation`, also if its body is not complete, by the same
   * rules as the prepared request. An incomplete response is never accepted and never
   * a duplicate: it is a network error if the body matters, and otherwise the error of
   * its status.
   */
  inline static _native::diplomat::result<std::unique_ptr<_native::ValidationResponse>, std::unique_ptr<_native::BindingError>> decode_http_response(_native::InvoiceOperation operation, const _native::HttpResponse& response);

  inline std::optional<uint16_t> http_status() const;

  inline _native::InvoiceOutcome outcome() const;

  /**
   * Whether ZATCA may have the reported or cleared invoice, and sending the same signed
   * XML again is the way to find out: the outcome is unknown. If the second answer is the
   * same, look into it yourself. ZATCA only recognises a duplicate for 24 hours. False
   * for a compliance check, which neither reports nor clears the invoice. The library
   * never sends anything again on its own.
   */
  inline bool should_resend_to_confirm() const;

  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> ensure_accepted() const;

  /**
   * Get the cleared invoice, after checking that ZATCA accepted it and that it is the
   * submitted one.
   *
   * Null means that ZATCA accepted the invoice and did not return it. Look for the cleared
   * invoice in an earlier response, and do not give the buyer the XML that you submitted.
   *
   * Fails unless ZATCA accepted the clearance request, and the returned invoice has the
   * same UUID and invoice hash, a new signature, and a QR code that belongs to both. A
   * duplicate works too, and fails if its body cannot be read. An error of the details type
   * `api_cleared_invoice` does not mean that ZATCA rejected the invoice.
   */
  inline _native::diplomat::result<_native::diplomat::maybe_null<std::unique_ptr<_native::ClearedInvoice>>, std::unique_ptr<_native::BindingError>> match_cleared_invoice(const _native::SignedInvoice& submitted) const;

  /**
   * Whether the response carries a cleared invoice, or one that cannot be read.
   */
  inline bool cleared_invoice_xml_present() const;

  /**
   * The decoded cleared invoice, or null when the response has none.
   * Fails when the content is not base64-encoded UTF-8 text without NUL, or when the body
   * of a duplicate cannot be read.
   */
  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> cleared_invoice_xml() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> cleared_invoice_xml_write(W& writeable_output) const;

  inline _native::diplomat::result<std::unique_ptr<_native::ValidationResults>, std::unique_ptr<_native::BindingError>> validation_results() const;

  inline std::optional<std::string> cleared_invoice_base64() const;
  template<typename W>
  inline std::optional<std::monostate> cleared_invoice_base64_write(W& writeable_output) const;

  /**
   * The parsed `reportingStatus`, or null when the response has none.
   */
  inline std::optional<_native::ReportingStatus> reporting_status() const;

  /**
   * The `reportingStatus` exactly as ZATCA sent it, or null when absent.
   */
  inline std::optional<std::string> reporting_status_raw() const;
  template<typename W>
  inline std::optional<std::monostate> reporting_status_raw_write(W& writeable_output) const;

  /**
   * The parsed `clearanceStatus`, or null when the response has none.
   */
  inline std::optional<_native::ClearanceStatus> clearance_status() const;

  /**
   * The `clearanceStatus` exactly as ZATCA sent it, or null when absent.
   */
  inline std::optional<std::string> clearance_status_raw() const;
  template<typename W>
  inline std::optional<std::monostate> clearance_status_raw_write(W& writeable_output) const;

  inline std::optional<std::string> qr_seller_status() const;
  template<typename W>
  inline std::optional<std::monostate> qr_seller_status_write(W& writeable_output) const;

  inline std::optional<std::string> qr_buyer_status() const;
  template<typename W>
  inline std::optional<std::monostate> qr_buyer_status_write(W& writeable_output) const;

    inline const _native::capi::ValidationResponse* AsFFI() const;
    inline _native::capi::ValidationResponse* AsFFI();
    inline static const _native::ValidationResponse* FromFFI(const _native::capi::ValidationResponse* ptr);
    inline static _native::ValidationResponse* FromFFI(_native::capi::ValidationResponse* ptr);
    inline static void operator delete(void* ptr);
private:
    ValidationResponse() = delete;
    ValidationResponse(const _native::ValidationResponse&) = delete;
    ValidationResponse(_native::ValidationResponse&&) noexcept = delete;
    ValidationResponse operator=(const _native::ValidationResponse&) = delete;
    ValidationResponse operator=(_native::ValidationResponse&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // _NATIVE_ValidationResponse_D_HPP
