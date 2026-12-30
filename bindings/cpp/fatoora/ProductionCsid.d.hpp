#ifndef fatoora_ProductionCsid_D_HPP
#define fatoora_ProductionCsid_D_HPP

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
namespace capi { struct Certificate; }
class Certificate;
namespace capi { struct HttpResponse; }
class HttpResponse;
namespace capi { struct ProductionCsid; }
class ProductionCsid;
class Environment;
} // namespace fatoora




namespace fatoora {
namespace capi {
    struct ProductionCsid;
} // namespace capi
} // namespace

namespace fatoora {
class ProductionCsid {
public:

  inline static diplomat::result<std::unique_ptr<fatoora::ProductionCsid>, std::unique_ptr<fatoora::BindingError>> new_(fatoora::Environment environment, std::optional<std::string_view> request_id, std::string_view token, std::string_view secret);

  /**
   * Decode the response to a first production credential request, for example one stored
   * before a restart. Decode a renewal with `RenewalOutcome` instead.
   * `environment` is the one the request went to: the response does not say it. An error
   * status is read from the status alone if the body is not complete. The body has the
   * token and secret, so protect it like the credentials.
   */
  inline static diplomat::result<std::unique_ptr<fatoora::ProductionCsid>, std::unique_ptr<fatoora::BindingError>> decode_response(fatoora::Environment environment, const fatoora::HttpResponse& response);

  inline diplomat::result<fatoora::Environment, std::unique_ptr<fatoora::BindingError>> env() const;

  inline std::optional<std::string> request_id() const;
  template<typename W>
  inline std::optional<std::monostate> request_id_write(W& writeable_output) const;

  inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> binary_security_token() const;
  template<typename W>
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> binary_security_token_write(W& writeable_output) const;

  inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> secret() const;
  template<typename W>
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> secret_write(W& writeable_output) const;

  /**
   * The certificate in the binary security token, to sign invoices with or to check its expiry.
   */
  inline diplomat::result<std::unique_ptr<fatoora::Certificate>, std::unique_ptr<fatoora::BindingError>> certificate() const;

    inline const fatoora::capi::ProductionCsid* AsFFI() const;
    inline fatoora::capi::ProductionCsid* AsFFI();
    inline static const fatoora::ProductionCsid* FromFFI(const fatoora::capi::ProductionCsid* ptr);
    inline static fatoora::ProductionCsid* FromFFI(fatoora::capi::ProductionCsid* ptr);
    inline static void operator delete(void* ptr);
private:
    ProductionCsid() = delete;
    ProductionCsid(const fatoora::ProductionCsid&) = delete;
    ProductionCsid(fatoora::ProductionCsid&&) noexcept = delete;
    ProductionCsid operator=(const fatoora::ProductionCsid&) = delete;
    ProductionCsid operator=(fatoora::ProductionCsid&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // fatoora_ProductionCsid_D_HPP
