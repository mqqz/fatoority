#ifndef _NATIVE_InvoiceSigner_D_HPP
#define _NATIVE_InvoiceSigner_D_HPP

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
namespace capi { struct Certificate; }
class Certificate;
namespace capi { struct FinalizedInvoice; }
class FinalizedInvoice;
namespace capi { struct InvoiceSigner; }
class InvoiceSigner;
namespace capi { struct SignedInvoice; }
class SignedInvoice;
namespace capi { struct SigningKey; }
class SigningKey;
} // namespace _native



namespace _native {
namespace capi {
    struct InvoiceSigner;
} // namespace capi
} // namespace

namespace _native {
class InvoiceSigner {
public:

  inline static _native::diplomat::result<std::unique_ptr<_native::InvoiceSigner>, std::unique_ptr<_native::BindingError>> from_pem(std::string_view cert_pem, std::string_view key_pem);

  inline static _native::diplomat::result<std::unique_ptr<_native::InvoiceSigner>, std::unique_ptr<_native::BindingError>> from_der(_native::diplomat::span<const uint8_t> cert_der, _native::diplomat::span<const uint8_t> key_der);

  /**
   * Combine a certificate with its private key; rejects a key that does not match.
   */
  inline static _native::diplomat::result<std::unique_ptr<_native::InvoiceSigner>, std::unique_ptr<_native::BindingError>> new_(const _native::Certificate& certificate, const _native::SigningKey& key);

  /**
   * The signing certificate.
   */
  inline std::unique_ptr<_native::Certificate> certificate() const;

  inline _native::diplomat::result<std::unique_ptr<_native::SignedInvoice>, std::unique_ptr<_native::BindingError>> sign(_native::FinalizedInvoice& invoice) const;

  /**
   * `sign` at a time that you give (RFC 3339) instead of the time of the system
   * clock. The certificate must be valid at that time, and it is the signing time in
   * the invoice. For an application that decides with another clock, such as its
   * database, and for tests. JavaScript's `sign` passes the time of the host,
   * because WASM has no clock.
   */
  inline _native::diplomat::result<std::unique_ptr<_native::SignedInvoice>, std::unique_ptr<_native::BindingError>> sign_at(_native::FinalizedInvoice& invoice, std::string_view signing_time) const;

  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> sign_xml(std::string_view xml) const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> sign_xml_write(std::string_view xml, W& writeable_output) const;

  /**
   * `sign_xml` at a time that you give (RFC 3339) instead of the time of the system
   * clock. The certificate must be valid at that time, and it is the signing time in
   * the invoice. For an application that decides with another clock, such as its
   * database, and for tests. JavaScript's `sign_xml` passes the time of the host,
   * because WASM has no clock.
   */
  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> sign_xml_at(std::string_view xml, std::string_view signing_time) const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> sign_xml_at_write(std::string_view xml, std::string_view signing_time, W& writeable_output) const;

    inline const _native::capi::InvoiceSigner* AsFFI() const;
    inline _native::capi::InvoiceSigner* AsFFI();
    inline static const _native::InvoiceSigner* FromFFI(const _native::capi::InvoiceSigner* ptr);
    inline static _native::InvoiceSigner* FromFFI(_native::capi::InvoiceSigner* ptr);
    inline static void operator delete(void* ptr);
private:
    InvoiceSigner() = delete;
    InvoiceSigner(const _native::InvoiceSigner&) = delete;
    InvoiceSigner(_native::InvoiceSigner&&) noexcept = delete;
    InvoiceSigner operator=(const _native::InvoiceSigner&) = delete;
    InvoiceSigner operator=(_native::InvoiceSigner&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // _NATIVE_InvoiceSigner_D_HPP
