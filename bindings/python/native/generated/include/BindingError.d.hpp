#ifndef _NATIVE_BindingError_D_HPP
#define _NATIVE_BindingError_D_HPP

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
namespace capi { struct IssuanceReport; }
class IssuanceReport;
namespace capi { struct ZatcaFinding; }
class ZatcaFinding;
} // namespace _native



namespace _native {
namespace capi {
    struct BindingError;
} // namespace capi
} // namespace

namespace _native {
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
  inline _native::diplomat::maybe_null<std::unique_ptr<_native::IssuanceReport>> issuance_report() const;

  /**
   * How many findings a failed check before issuance has, warnings too; 0 for every
   * other error.
   */
  inline size_t issuance_findings_len() const;

  /**
   * The finding at `index`: those of the profile report, then those of the checks that
   * it does not cover. Null if there is none.
   */
  inline _native::diplomat::maybe_null<std::unique_ptr<_native::ZatcaFinding>> issuance_finding(size_t index) const;

    inline const _native::capi::BindingError* AsFFI() const;
    inline _native::capi::BindingError* AsFFI();
    inline static const _native::BindingError* FromFFI(const _native::capi::BindingError* ptr);
    inline static _native::BindingError* FromFFI(_native::capi::BindingError* ptr);
    inline static void operator delete(void* ptr);
private:
    BindingError() = delete;
    BindingError(const _native::BindingError&) = delete;
    BindingError(_native::BindingError&&) noexcept = delete;
    BindingError operator=(const _native::BindingError&) = delete;
    BindingError operator=(_native::BindingError&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // _NATIVE_BindingError_D_HPP
