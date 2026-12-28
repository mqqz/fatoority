#ifndef _NATIVE_RenewalOutcome_D_HPP
#define _NATIVE_RenewalOutcome_D_HPP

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
namespace capi { struct HttpResponse; }
class HttpResponse;
namespace capi { struct ProductionCsid; }
class ProductionCsid;
namespace capi { struct RenewalOutcome; }
class RenewalOutcome;
class Environment;
} // namespace _native



namespace _native {
namespace capi {
    struct RenewalOutcome;
} // namespace capi
} // namespace

namespace _native {
/**
 * What ZATCA returned for a renewal. Exactly one of the two credentials is
 * present: compliance credentials that must pass the compliance checks first, or
 * the new production credentials. Keep the current production credentials until
 * you have the new ones.
 */
class RenewalOutcome {
public:

  /**
   * Decode the response to a renewal, for example one stored before a restart.
   * `environment` is the one the request went to: the response does not say it. An error
   * status is read from the status alone if the body is not complete. The body has the
   * token and secret, so protect it like the credentials.
   */
  inline static _native::diplomat::result<std::unique_ptr<_native::RenewalOutcome>, std::unique_ptr<_native::BindingError>> decode_response(_native::Environment environment, const _native::HttpResponse& response);

  /**
   * The credentials for the compliance checks, to exchange for production
   * credentials afterwards. Absent when the renewal is complete.
   */
  inline _native::diplomat::result<_native::diplomat::maybe_null<std::unique_ptr<_native::ComplianceCsid>>, std::unique_ptr<_native::BindingError>> compliance_csid() const;

  /**
   * The new production credentials. Absent while compliance checks are required.
   */
  inline _native::diplomat::result<_native::diplomat::maybe_null<std::unique_ptr<_native::ProductionCsid>>, std::unique_ptr<_native::BindingError>> production_csid() const;

    inline const _native::capi::RenewalOutcome* AsFFI() const;
    inline _native::capi::RenewalOutcome* AsFFI();
    inline static const _native::RenewalOutcome* FromFFI(const _native::capi::RenewalOutcome* ptr);
    inline static _native::RenewalOutcome* FromFFI(_native::capi::RenewalOutcome* ptr);
    inline static void operator delete(void* ptr);
private:
    RenewalOutcome() = delete;
    RenewalOutcome(const _native::RenewalOutcome&) = delete;
    RenewalOutcome(_native::RenewalOutcome&&) noexcept = delete;
    RenewalOutcome operator=(const _native::RenewalOutcome&) = delete;
    RenewalOutcome operator=(_native::RenewalOutcome&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // _NATIVE_RenewalOutcome_D_HPP
