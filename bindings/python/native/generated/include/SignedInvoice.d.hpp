#ifndef _NATIVE_SignedInvoice_D_HPP
#define _NATIVE_SignedInvoice_D_HPP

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
namespace capi { struct ChainPosition; }
class ChainPosition;
namespace capi { struct InvoiceData; }
class InvoiceData;
namespace capi { struct InvoiceTotals; }
class InvoiceTotals;
namespace capi { struct LocallyValidatedInvoice; }
class LocallyValidatedInvoice;
namespace capi { struct SignedInvoice; }
class SignedInvoice;
} // namespace _native



namespace _native {
namespace capi {
    struct SignedInvoice;
} // namespace capi
} // namespace

namespace _native {
class SignedInvoice {
public:

  inline static _native::diplomat::result<std::unique_ptr<_native::SignedInvoice>, std::unique_ptr<_native::BindingError>> from_xml(std::string_view value);

  inline static _native::diplomat::result<std::unique_ptr<_native::SignedInvoice>, std::unique_ptr<_native::BindingError>> from_file(std::string_view value);

  /**
   * Read a signed invoice from its submission JSON, as version 0.5.0 or later wrote it,
   * here or with `fatoora invoice-request`. The invoice keeps the exact XML and passes the
   * same checks as signed XML. The UUID and the hash in the JSON must be those of the XML.
   * Changes that the invoice hash leaves out, such as other line endings or comments, are
   * not noticed.
   */
  inline static _native::diplomat::result<std::unique_ptr<_native::SignedInvoice>, std::unique_ptr<_native::BindingError>> from_submission_json(std::string_view json);

  inline _native::diplomat::result<std::unique_ptr<_native::InvoiceData>, std::unique_ptr<_native::BindingError>> data() const;

  inline _native::diplomat::result<std::unique_ptr<_native::InvoiceTotals>, std::unique_ptr<_native::BindingError>> totals() const;

  /**
   * Fail unless the invoice has the position's counter and previous hash.
   *
   * The error has an issue for each value that differs. Nothing else is checked.
   */
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> ensure_chain_position(const _native::ChainPosition& position) const;

  /**
   * Check the invoice strictly, as the last step before you issue and send it.
   *
   * Runs every stage of the local ZATCA profile that applies, and checks that the invoice
   * has the counter and previous hash of `position`, and that the signing certificate
   * has the VAT number of the seller (the buyer, if self-billed), permits this type of
   * invoice and is within its validity period. A certificate that states no VAT number
   * or no invoice types gives a warning.
   *
   * Fails with a validation error if a check finds an error. The error has every
   * finding and the report.
   *
   * `evaluated_at` is the RFC 3339 time for the time-dependent rules and the
   * certificate, now if absent. Success does not mean that ZATCA accepts the invoice.
   */
  inline _native::diplomat::result<std::unique_ptr<_native::LocallyValidatedInvoice>, std::unique_ptr<_native::BindingError>> validate_for_issuance(const _native::ChainPosition& position, std::optional<std::string_view> evaluated_at) const;

  /**
   * The Base64 invoice hash, calculated from the signed XML on each call. It always
   * equals the stored hash, which needs no calculation.
   */
  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> compute_invoice_hash() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> compute_invoice_hash_write(W& writeable_output) const;

  /**
   * Deprecated: the former name of `compute_invoice_hash`.
   */
  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> hash() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> hash_write(W& writeable_output) const;

  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> xml() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> xml_write(W& writeable_output) const;

  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> qr_code() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> qr_code_write(W& writeable_output) const;

  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> signature() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> signature_write(W& writeable_output) const;

  /**
   * The public key of the signing certificate as Base64 DER text, not a `PublicKey`.
   */
  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> public_key() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> public_key_write(W& writeable_output) const;

  /**
   * The Base64 invoice hash stored in the signed XML. The next invoice needs it as its
   * previous invoice hash. Signing and reading signed XML fail unless it matches the
   * content. ZATCA's clearance does not change it.
   */
  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> invoice_hash() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> invoice_hash_write(W& writeable_output) const;

  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> to_xml_base64() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> to_xml_base64_write(W& writeable_output) const;

  /**
   * The JSON body that ZATCA receives when the invoice is reported, cleared or checked for
   * compliance: the invoice hash, the UUID and the exact signed XML in Base64. It has no
   * credentials, but it does contain the whole invoice, so do not log it. The order of the
   * fields and the spacing may change between versions of this library.
   */
  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> to_submission_json() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> to_submission_json_write(W& writeable_output) const;

  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> issuer() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> issuer_write(W& writeable_output) const;

  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> serial() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> serial_write(W& writeable_output) const;

  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> cert_hash() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> cert_hash_write(W& writeable_output) const;

  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> signed_props_hash() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> signed_props_hash_write(W& writeable_output) const;

  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> signing_time() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> signing_time_write(W& writeable_output) const;

  /**
   * Whether the invoice carries a ZATCA key signature.
   */
  inline _native::diplomat::result<bool, std::unique_ptr<_native::BindingError>> zatca_key_signature_present() const;

  /**
   * Base64 signature value of the signing certificate, or null when absent.
   */
  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> zatca_key_signature() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> zatca_key_signature_write(W& writeable_output) const;

  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> into_xml();
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> into_xml_write(W& writeable_output);

    inline const _native::capi::SignedInvoice* AsFFI() const;
    inline _native::capi::SignedInvoice* AsFFI();
    inline static const _native::SignedInvoice* FromFFI(const _native::capi::SignedInvoice* ptr);
    inline static _native::SignedInvoice* FromFFI(_native::capi::SignedInvoice* ptr);
    inline static void operator delete(void* ptr);
private:
    SignedInvoice() = delete;
    SignedInvoice(const _native::SignedInvoice&) = delete;
    SignedInvoice(_native::SignedInvoice&&) noexcept = delete;
    SignedInvoice operator=(const _native::SignedInvoice&) = delete;
    SignedInvoice operator=(_native::SignedInvoice&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // _NATIVE_SignedInvoice_D_HPP
