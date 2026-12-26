#ifndef fatoora_RenewalRequest_D_HPP
#define fatoora_RenewalRequest_D_HPP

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
namespace capi { struct Bytes; }
class Bytes;
namespace capi { struct HttpResponse; }
class HttpResponse;
namespace capi { struct RenewalOutcome; }
class RenewalOutcome;
class Environment;
} // namespace fatoora




namespace fatoora {
namespace capi {
    struct RenewalRequest;
} // namespace capi
} // namespace

namespace fatoora {
/**
 * Owned request and decoding context; contains credentials.
 */
class RenewalRequest {
public:

  inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> method() const;
  template<typename W>
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> method_write(W& writeable_output) const;

  inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> url() const;
  template<typename W>
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> url_write(W& writeable_output) const;

  inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> headers_json() const;
  template<typename W>
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> headers_json_write(W& writeable_output) const;

  inline diplomat::result<std::unique_ptr<fatoora::Bytes>, std::unique_ptr<fatoora::BindingError>> body() const;

  /**
   * The environment of this request. Store it with the response to decode that later
   * with `RenewalOutcome`.
   */
  inline diplomat::result<fatoora::Environment, std::unique_ptr<fatoora::BindingError>> env() const;

  inline diplomat::result<std::unique_ptr<fatoora::RenewalOutcome>, std::unique_ptr<fatoora::BindingError>> decode(uint16_t status, diplomat::span<const uint8_t> body) const;

  /**
   * Decode a response from `ZatcaClient.send`. A body that is not complete is a network
   * error, unless the status says enough.
   */
  inline diplomat::result<std::unique_ptr<fatoora::RenewalOutcome>, std::unique_ptr<fatoora::BindingError>> decode_response(const fatoora::HttpResponse& response) const;

    inline const fatoora::capi::RenewalRequest* AsFFI() const;
    inline fatoora::capi::RenewalRequest* AsFFI();
    inline static const fatoora::RenewalRequest* FromFFI(const fatoora::capi::RenewalRequest* ptr);
    inline static fatoora::RenewalRequest* FromFFI(fatoora::capi::RenewalRequest* ptr);
    inline static void operator delete(void* ptr);
private:
    RenewalRequest() = delete;
    RenewalRequest(const fatoora::RenewalRequest&) = delete;
    RenewalRequest(fatoora::RenewalRequest&&) noexcept = delete;
    RenewalRequest operator=(const fatoora::RenewalRequest&) = delete;
    RenewalRequest operator=(fatoora::RenewalRequest&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // fatoora_RenewalRequest_D_HPP
