#ifndef fatoora_RenewalOutcome_D_HPP
#define fatoora_RenewalOutcome_D_HPP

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
namespace capi { struct HttpResponse; }
class HttpResponse;
namespace capi { struct ProductionCsid; }
class ProductionCsid;
namespace capi { struct RenewalOutcome; }
class RenewalOutcome;
class Environment;
} // namespace fatoora




namespace fatoora {
namespace capi {
    struct RenewalOutcome;
} // namespace capi
} // namespace

namespace fatoora {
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
  inline static diplomat::result<std::unique_ptr<fatoora::RenewalOutcome>, std::unique_ptr<fatoora::BindingError>> decode_response(fatoora::Environment environment, const fatoora::HttpResponse& response);

  /**
   * The credentials for the compliance checks, to exchange for production
   * credentials afterwards. Absent when the renewal is complete.
   */
  inline diplomat::result<diplomat::maybe_null<std::unique_ptr<fatoora::ComplianceCsid>>, std::unique_ptr<fatoora::BindingError>> compliance_csid() const;

  /**
   * The new production credentials. Absent while compliance checks are required.
   */
  inline diplomat::result<diplomat::maybe_null<std::unique_ptr<fatoora::ProductionCsid>>, std::unique_ptr<fatoora::BindingError>> production_csid() const;

    inline const fatoora::capi::RenewalOutcome* AsFFI() const;
    inline fatoora::capi::RenewalOutcome* AsFFI();
    inline static const fatoora::RenewalOutcome* FromFFI(const fatoora::capi::RenewalOutcome* ptr);
    inline static fatoora::RenewalOutcome* FromFFI(fatoora::capi::RenewalOutcome* ptr);
    inline static void operator delete(void* ptr);
private:
    RenewalOutcome() = delete;
    RenewalOutcome(const fatoora::RenewalOutcome&) = delete;
    RenewalOutcome(fatoora::RenewalOutcome&&) noexcept = delete;
    RenewalOutcome operator=(const fatoora::RenewalOutcome&) = delete;
    RenewalOutcome operator=(fatoora::RenewalOutcome&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // fatoora_RenewalOutcome_D_HPP
