#ifndef _NATIVE_ClearedInvoice_D_HPP
#define _NATIVE_ClearedInvoice_D_HPP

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
} // namespace _native



namespace _native {
namespace capi {
    struct ClearedInvoice;
} // namespace capi
} // namespace

namespace _native {
/**
 * The invoice that ZATCA returned for a clearance request, matched with the submitted
 * one: the same content, with a new signature and QR code. Give the buyer this one.
 *
 * It is not proven to come from ZATCA, and matching does not check the new signature.
 */
class ClearedInvoice {
public:

  /**
   * The exact XML that ZATCA returned. Store it without changes.
   */
  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> xml() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> xml_write(W& writeable_output) const;

  /**
   * The UUID, the same as in the submitted invoice.
   */
  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> uuid() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> uuid_write(W& writeable_output) const;

  /**
   * The invoice hash of the returned XML, the same as of the submitted invoice.
   */
  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> invoice_hash() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> invoice_hash_write(W& writeable_output) const;

  /**
   * The QR code to print on the invoice, in Base64.
   */
  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> qr_code() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> qr_code_write(W& writeable_output) const;

  /**
   * Verify the signature that ZATCA added, with the certificate inside the XML.
   *
   * Success does not mean that the certificate is from ZATCA: its issuer, expiry and
   * revocation are not checked. This always fails for an invoice from the developer
   * sandbox, whose sample certificate does not belong to the signature.
   */
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> verify_signature() const;

    inline const _native::capi::ClearedInvoice* AsFFI() const;
    inline _native::capi::ClearedInvoice* AsFFI();
    inline static const _native::ClearedInvoice* FromFFI(const _native::capi::ClearedInvoice* ptr);
    inline static _native::ClearedInvoice* FromFFI(_native::capi::ClearedInvoice* ptr);
    inline static void operator delete(void* ptr);
private:
    ClearedInvoice() = delete;
    ClearedInvoice(const _native::ClearedInvoice&) = delete;
    ClearedInvoice(_native::ClearedInvoice&&) noexcept = delete;
    ClearedInvoice operator=(const _native::ClearedInvoice&) = delete;
    ClearedInvoice operator=(_native::ClearedInvoice&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // _NATIVE_ClearedInvoice_D_HPP
