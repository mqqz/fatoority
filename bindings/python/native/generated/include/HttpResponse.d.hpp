#ifndef _NATIVE_HttpResponse_D_HPP
#define _NATIVE_HttpResponse_D_HPP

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
} // namespace _native



namespace _native {
namespace capi {
    struct HttpResponse;
} // namespace capi
} // namespace

namespace _native {
/**
 * An HTTP response as it arrived, before it is decoded. Store its status and body, with
 * the operation or environment of the request, to decode it again later.
 *
 * The body can have an invoice, or the token and secret of new credentials, so protect
 * it and keep it out of your logs.
 */
class HttpResponse {
public:

  inline static _native::diplomat::result<std::unique_ptr<_native::HttpResponse>, std::unique_ptr<_native::BindingError>> received(uint16_t status, std::string_view headers_json, _native::diplomat::span<const uint8_t> body);

  inline static _native::diplomat::result<std::unique_ptr<_native::HttpResponse>, std::unique_ptr<_native::BindingError>> interrupted(uint16_t status, std::string_view headers_json, _native::diplomat::span<const uint8_t> body, std::string_view message);

  inline static _native::diplomat::result<std::unique_ptr<_native::HttpResponse>, std::unique_ptr<_native::BindingError>> too_large(uint16_t status, std::string_view headers_json, _native::diplomat::span<const uint8_t> body, uint32_t limit);

  /**
   * The HTTP status.
   */
  inline uint16_t status() const;

  /**
   * Every header, as a JSON list of name and value pairs.
   */
  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> headers_json() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> headers_json_write(W& writeable_output) const;

  /**
   * The first header with this name, in any case, or null when there is none.
   */
  inline std::optional<std::string> header(std::string_view name) const;
  template<typename W>
  inline std::optional<std::monostate> header_write(std::string_view name, W& writeable_output) const;

  /**
   * The exact bytes of the body, or those that arrived if it is not complete.
   */
  inline _native::diplomat::result<std::unique_ptr<_native::Bytes>, std::unique_ptr<_native::BindingError>> body() const;

  /**
   * Whether the whole body was read. It is not if the connection broke, the request
   * timed out or the body is larger than the limit. If you store an incomplete response,
   * store that it is incomplete too.
   */
  inline bool is_complete() const;

  /**
   * The limit in bytes, if the body was not read to the end because it is larger than
   * that, or null: for a complete body and for one that broke off. Store it with an
   * incomplete response, because the two give different errors.
   */
  inline std::optional<uint32_t> exceeded_limit() const;

  /**
   * How many seconds the server asks you to wait, from the `Retry-After` header, or
   * null when it does not say.
   */
  inline std::optional<uint32_t> retry_after_seconds() const;

    inline const _native::capi::HttpResponse* AsFFI() const;
    inline _native::capi::HttpResponse* AsFFI();
    inline static const _native::HttpResponse* FromFFI(const _native::capi::HttpResponse* ptr);
    inline static _native::HttpResponse* FromFFI(_native::capi::HttpResponse* ptr);
    inline static void operator delete(void* ptr);
private:
    HttpResponse() = delete;
    HttpResponse(const _native::HttpResponse&) = delete;
    HttpResponse(_native::HttpResponse&&) noexcept = delete;
    HttpResponse operator=(const _native::HttpResponse&) = delete;
    HttpResponse operator=(_native::HttpResponse&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // _NATIVE_HttpResponse_D_HPP
