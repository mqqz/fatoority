#ifndef _NATIVE_IssuanceReport_D_HPP
#define _NATIVE_IssuanceReport_D_HPP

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
namespace capi { struct ZatcaFinding; }
class ZatcaFinding;
namespace capi { struct ZatcaValidationReport; }
class ZatcaValidationReport;
class IssuanceOutcome;
} // namespace _native



namespace _native {
namespace capi {
    struct IssuanceReport;
} // namespace capi
} // namespace

namespace _native {
/**
 * Everything one run of the checks before issuance established, whether it passed or not.
 *
 * This is the record to store. Its outcome is the verdict on the whole run, and its
 * findings include those about the counter and the certificate, which the profile report
 * alone does not have.
 */
class IssuanceReport {
public:

  /**
   * The verdict on the whole run.
   */
  inline _native::IssuanceOutcome outcome() const;

  /**
   * The report of the ZATCA profile alone, with the profile, the evaluation time and the
   * coverage of each stage. It is not the verdict: it can be valid in a rejected run,
   * when only the counter or the certificate is wrong.
   */
  inline std::unique_ptr<_native::ZatcaValidationReport> profile_report() const;

  inline size_t additional_findings_len() const;

  /**
   * The finding at `index` of the checks that the profile does not have, about the
   * counter and the certificate; errors and warnings.
   */
  inline _native::diplomat::result<std::unique_ptr<_native::ZatcaFinding>, std::unique_ptr<_native::BindingError>> additional_finding(size_t index) const;

  /**
   * The report serialized as JSON: `schema_version`, `outcome`, `profile_report` and
   * `additional_findings`.
   */
  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> to_json() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> to_json_write(W& writeable_output) const;

    inline const _native::capi::IssuanceReport* AsFFI() const;
    inline _native::capi::IssuanceReport* AsFFI();
    inline static const _native::IssuanceReport* FromFFI(const _native::capi::IssuanceReport* ptr);
    inline static _native::IssuanceReport* FromFFI(_native::capi::IssuanceReport* ptr);
    inline static void operator delete(void* ptr);
private:
    IssuanceReport() = delete;
    IssuanceReport(const _native::IssuanceReport&) = delete;
    IssuanceReport(_native::IssuanceReport&&) noexcept = delete;
    IssuanceReport operator=(const _native::IssuanceReport&) = delete;
    IssuanceReport operator=(_native::IssuanceReport&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // _NATIVE_IssuanceReport_D_HPP
