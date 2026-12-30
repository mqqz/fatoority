#ifndef fatoora_ZatcaClientBuilder_D_HPP
#define fatoora_ZatcaClientBuilder_D_HPP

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
namespace capi { struct Config; }
class Config;
namespace capi { struct ZatcaClient; }
class ZatcaClient;
namespace capi { struct ZatcaClientBuilder; }
class ZatcaClientBuilder;
} // namespace fatoora




namespace fatoora {
namespace capi {
    struct ZatcaClientBuilder;
} // namespace capi
} // namespace

namespace fatoora {
/**
 * Settings for a client. Everything you do not set keeps its default: 60
 * seconds for a request, 10 seconds to connect, 16 MiB for a response, the
 * address of the environment, and the proxy settings of the system.
 */
class ZatcaClientBuilder {
public:

  inline static std::unique_ptr<fatoora::ZatcaClientBuilder> new_(const fatoora::Config& config);

  /**
   * Limit each whole request, from connecting until the response is read, in
   * milliseconds. After a timeout ZATCA may still have processed the request.
   */
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> set_timeout(uint32_t timeout_ms);

  /**
   * Limit making a connection, with the DNS lookup and the TLS handshake, in
   * milliseconds. It counts towards the timeout of the request.
   */
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> set_connect_timeout(uint32_t timeout_ms);

  /**
   * Limit the size of a response, in bytes. Reading stops at the limit, and the
   * request fails with a network error.
   */
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> set_max_response_bytes(uint32_t bytes);

  /**
   * Send the requests, with the credentials and invoices in them, to another
   * address: a test server, or a gateway that you are allowed to use. A
   * production client only takes an https address, or http to this machine.
   */
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> set_endpoint(std::string_view url);

  /**
   * Send every request through this HTTP proxy, whatever the proxy settings of
   * the system are. The URL can have a user name and password. A production
   * client does not take a proxy together with an http endpoint.
   */
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> set_proxy(std::string_view url);

  /**
   * Connect directly, and ignore the proxy settings of the system.
   */
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> disable_proxy();

  /**
   * Make the sandbox answer every clearance as if ZATCA had disabled clearance, to try
   * what your application does then. It changes nothing at ZATCA. For simulation and
   * production it is an invalid setting.
   */
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> disable_sandbox_clearance();

  /**
   * Create the client. Invalid settings are reported here. The builder can be
   * used again.
   */
  inline diplomat::result<std::unique_ptr<fatoora::ZatcaClient>, std::unique_ptr<fatoora::BindingError>> build() const;

    inline const fatoora::capi::ZatcaClientBuilder* AsFFI() const;
    inline fatoora::capi::ZatcaClientBuilder* AsFFI();
    inline static const fatoora::ZatcaClientBuilder* FromFFI(const fatoora::capi::ZatcaClientBuilder* ptr);
    inline static fatoora::ZatcaClientBuilder* FromFFI(fatoora::capi::ZatcaClientBuilder* ptr);
    inline static void operator delete(void* ptr);
private:
    ZatcaClientBuilder() = delete;
    ZatcaClientBuilder(const fatoora::ZatcaClientBuilder&) = delete;
    ZatcaClientBuilder(fatoora::ZatcaClientBuilder&&) noexcept = delete;
    ZatcaClientBuilder operator=(const fatoora::ZatcaClientBuilder&) = delete;
    ZatcaClientBuilder operator=(fatoora::ZatcaClientBuilder&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // fatoora_ZatcaClientBuilder_D_HPP
