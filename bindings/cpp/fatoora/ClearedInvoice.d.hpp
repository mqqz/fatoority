#ifndef fatoora_ClearedInvoice_D_HPP
#define fatoora_ClearedInvoice_D_HPP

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
} // namespace fatoora




namespace fatoora {
namespace capi {
    struct ClearedInvoice;
} // namespace capi
} // namespace

namespace fatoora {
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
  inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> xml() const;
  template<typename W>
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> xml_write(W& writeable_output) const;

  /**
   * The UUID, the same as in the submitted invoice.
   */
  inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> uuid() const;
  template<typename W>
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> uuid_write(W& writeable_output) const;

  /**
   * The invoice hash of the returned XML, the same as of the submitted invoice.
   */
  inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> invoice_hash() const;
  template<typename W>
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> invoice_hash_write(W& writeable_output) const;

  /**
   * The QR code to print on the invoice, in Base64.
   */
  inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> qr_code() const;
  template<typename W>
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> qr_code_write(W& writeable_output) const;

  /**
   * Verify the new signature with the certificate inside the XML.
   *
   * Success does not mean that the certificate is from ZATCA: its issuer, expiry and
   * revocation are not checked. This always fails for an invoice from the developer
   * sandbox, whose sample certificate does not belong to the signature.
   */
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> verify_signature() const;

  /**
   * The certificate that is next to the new signature in the XML, to record who signed
   * or to notice that the key changed. It is read and not checked: `verify_signature`
   * says whether its key made the signature, and nothing says that it is ZATCA's.
   * Compare `public_key_spki_der` of the certificates: the simulation signs with a
   * P-256 key, for which `public_key` is an error. An error if the XML does not have
   * exactly one certificate that can be read.
   */
  inline diplomat::result<std::unique_ptr<fatoora::Certificate>, std::unique_ptr<fatoora::BindingError>> signer_certificate() const;

    inline const fatoora::capi::ClearedInvoice* AsFFI() const;
    inline fatoora::capi::ClearedInvoice* AsFFI();
    inline static const fatoora::ClearedInvoice* FromFFI(const fatoora::capi::ClearedInvoice* ptr);
    inline static fatoora::ClearedInvoice* FromFFI(fatoora::capi::ClearedInvoice* ptr);
    inline static void operator delete(void* ptr);
private:
    ClearedInvoice() = delete;
    ClearedInvoice(const fatoora::ClearedInvoice&) = delete;
    ClearedInvoice(fatoora::ClearedInvoice&&) noexcept = delete;
    ClearedInvoice operator=(const fatoora::ClearedInvoice&) = delete;
    ClearedInvoice operator=(fatoora::ClearedInvoice&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // fatoora_ClearedInvoice_D_HPP
