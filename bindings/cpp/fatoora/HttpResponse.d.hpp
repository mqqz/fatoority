#ifndef fatoora_HttpResponse_D_HPP
#define fatoora_HttpResponse_D_HPP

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
} // namespace fatoora




namespace fatoora {
namespace capi {
    struct HttpResponse;
} // namespace capi
} // namespace

namespace fatoora {
/**
 * An HTTP response as it arrived, before it is decoded. Store its status and body, with
 * the operation or environment of the request, to decode it again later.
 *
 * The body can have an invoice, or the token and secret of new credentials, so protect
 * it and keep it out of your logs.
 */
class HttpResponse {
public:

  /**
   * A response that you received with your own HTTP client or stored, for
   * `decode_response` of the request or `ValidationResponse::decode_http_response`. Then
   * add its headers: they say how long to wait. If part of the body is missing, call
   * `mark_incomplete`.
   */
  inline static diplomat::result<std::unique_ptr<fatoora::HttpResponse>, std::unique_ptr<fatoora::BindingError>> new_(uint16_t status, diplomat::span<const uint8_t> body);

  /**
   * Add a header to a response that you made yourself. Repeat it for each value.
   */
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> add_header(std::string_view name, std::string_view value);

  /**
   * Say that part of the body is missing in a response that you made yourself, because
   * the connection broke, for example. It is then never decoded as ZATCA's whole answer.
   */
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> mark_incomplete();

  /**
   * Say that the body of a response that you made yourself was not read to the end,
   * because it is larger than `limit` bytes. The response is then not complete, and
   * decoding it gives the error for a response that is too large, which the same
   * request gets again until the limit is raised.
   */
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> mark_too_large(uint32_t limit);

  /**
   * The HTTP status.
   */
  inline uint16_t status() const;

  /**
   * Every header, as a JSON list of name and value pairs.
   */
  inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> headers_json() const;
  template<typename W>
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> headers_json_write(W& writeable_output) const;

  /**
   * The first header with this name, in any case, or null when there is none.
   */
  inline std::optional<std::string> header(std::string_view name) const;
  template<typename W>
  inline std::optional<std::monostate> header_write(std::string_view name, W& writeable_output) const;

  /**
   * The exact bytes of the body, or those that arrived if it is not complete.
   */
  inline diplomat::result<std::unique_ptr<fatoora::Bytes>, std::unique_ptr<fatoora::BindingError>> body() const;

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

    inline const fatoora::capi::HttpResponse* AsFFI() const;
    inline fatoora::capi::HttpResponse* AsFFI();
    inline static const fatoora::HttpResponse* FromFFI(const fatoora::capi::HttpResponse* ptr);
    inline static fatoora::HttpResponse* FromFFI(fatoora::capi::HttpResponse* ptr);
    inline static void operator delete(void* ptr);
private:
    HttpResponse() = delete;
    HttpResponse(const fatoora::HttpResponse&) = delete;
    HttpResponse(fatoora::HttpResponse&&) noexcept = delete;
    HttpResponse operator=(const fatoora::HttpResponse&) = delete;
    HttpResponse operator=(fatoora::HttpResponse&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // fatoora_HttpResponse_D_HPP
