#ifndef fatoora_BindingError_D_HPP
#define fatoora_BindingError_D_HPP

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
namespace capi { struct IssuanceReport; }
class IssuanceReport;
namespace capi { struct ZatcaFinding; }
class ZatcaFinding;
class InvoiceOutcome;
} // namespace fatoora




namespace fatoora {
namespace capi {
    struct BindingError;
} // namespace capi
} // namespace

namespace fatoora {
class BindingError {
public:

  inline int32_t code() const;

  inline std::string message() const;
  template<typename W>
  inline void message_write(W& writeable_output) const;

  inline std::string details_json() const;
  template<typename W>
  inline void details_json_write(W& writeable_output) const;

  /**
   * The report of a failed check before issuance, with its outcome and every finding, or
   * null for every other error.
   */
  inline diplomat::maybe_null<std::unique_ptr<fatoora::IssuanceReport>> issuance_report() const;

  /**
   * How many findings a failed check before issuance has, warnings too; 0 for every
   * other error.
   */
  inline size_t issuance_findings_len() const;

  /**
   * The finding at `index`: those of the profile report, then those of the checks that
   * it does not cover. Null if there is none.
   */
  inline diplomat::maybe_null<std::unique_ptr<fatoora::ZatcaFinding>> issuance_finding(size_t index) const;

  /**
   * The HTTP status, or absent when no response arrived.
   */
  inline std::optional<uint16_t> http_status() const;

  /**
   * Whether the same request may succeed later without a change. It does not say
   * whether ZATCA received this one.
   */
  inline bool is_transient() const;

  /**
   * Whether the request certainly never left. False does not mean that ZATCA
   * received it. An error that is not from a request, such as one from loading an
   * invoice, is false too.
   */
  inline bool is_unsent() const;

  /**
   * Whether ZATCA may have the reported or cleared invoice, and sending the same signed
   * XML again is the way to find out. If the answer was too large, raise the limit first.
   * False does not mean that the outcome is known, or that there is nothing to send: see
   * `is_unsent` and `is_transient`.
   */
  inline bool should_resend_to_confirm() const;

  /**
   * Whether ZATCA answered a clearance with its message that clearance is disabled. The
   * invoice is neither cleared nor reported: pass the same signed invoice to
   * `report_standard_invoice`. False for any other HTTP 303, and for a message that is not
   * in English.
   */
  inline bool is_clearance_disabled() const;

  /**
   * How many seconds the server asked to wait, if it did.
   */
  inline std::optional<uint32_t> retry_after_seconds() const;

  /**
   * What ZATCA decided about the invoice, if this error is an answer of ZATCA that could
   * be read: the same value as `ValidationResponse::outcome`. A rejection with HTTP 400
   * is `Rejected`, like one with HTTP 200. Absent if there is no answer to read: nothing
   * arrived, it broke off, or it had another error status than 400. See `should_resend_to_confirm`
   * then.
   */
  inline std::optional<fatoora::InvoiceOutcome> outcome() const;

    inline const fatoora::capi::BindingError* AsFFI() const;
    inline fatoora::capi::BindingError* AsFFI();
    inline static const fatoora::BindingError* FromFFI(const fatoora::capi::BindingError* ptr);
    inline static fatoora::BindingError* FromFFI(fatoora::capi::BindingError* ptr);
    inline static void operator delete(void* ptr);
private:
    BindingError() = delete;
    BindingError(const fatoora::BindingError&) = delete;
    BindingError(fatoora::BindingError&&) noexcept = delete;
    BindingError operator=(const fatoora::BindingError&) = delete;
    BindingError operator=(fatoora::BindingError&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // fatoora_BindingError_D_HPP
