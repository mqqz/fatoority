#ifndef _NATIVE_RenewalRequest_D_HPP
#define _NATIVE_RenewalRequest_D_HPP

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
namespace capi { struct Bytes; }
class Bytes;
namespace capi { struct HttpResponse; }
class HttpResponse;
namespace capi { struct RenewalOutcome; }
class RenewalOutcome;
class Environment;
} // namespace _native



namespace _native {
namespace capi {
    struct RenewalRequest;
} // namespace capi
} // namespace

namespace _native {
/**
 * Owned request and decoding context; contains credentials.
 */
class RenewalRequest {
public:

  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> method() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> method_write(W& writeable_output) const;

  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> url() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> url_write(W& writeable_output) const;

  /**
   * For `ZatcaClient::ensure_endpoint`.
   */
  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> endpoint() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> endpoint_write(W& writeable_output) const;

  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> headers_json() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> headers_json_write(W& writeable_output) const;

  inline _native::diplomat::result<std::unique_ptr<_native::Bytes>, std::unique_ptr<_native::BindingError>> body() const;

  /**
   * The environment of this request. Store it with the response to decode that later
   * with `RenewalOutcome`.
   */
  inline _native::diplomat::result<_native::Environment, std::unique_ptr<_native::BindingError>> env() const;

  inline _native::diplomat::result<std::unique_ptr<_native::RenewalOutcome>, std::unique_ptr<_native::BindingError>> decode(uint16_t status, _native::diplomat::span<const uint8_t> body) const;

  /**
   * Decode a response from `ZatcaClient.send`. A body that is not complete is a network
   * error, unless the status says enough.
   */
  inline _native::diplomat::result<std::unique_ptr<_native::RenewalOutcome>, std::unique_ptr<_native::BindingError>> decode_response(const _native::HttpResponse& response) const;

    inline const _native::capi::RenewalRequest* AsFFI() const;
    inline _native::capi::RenewalRequest* AsFFI();
    inline static const _native::RenewalRequest* FromFFI(const _native::capi::RenewalRequest* ptr);
    inline static _native::RenewalRequest* FromFFI(_native::capi::RenewalRequest* ptr);
    inline static void operator delete(void* ptr);
private:
    RenewalRequest() = delete;
    RenewalRequest(const _native::RenewalRequest&) = delete;
    RenewalRequest(_native::RenewalRequest&&) noexcept = delete;
    RenewalRequest operator=(const _native::RenewalRequest&) = delete;
    RenewalRequest operator=(_native::RenewalRequest&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // _NATIVE_RenewalRequest_D_HPP
