#ifndef fatoora_SignedInvoice_D_HPP
#define fatoora_SignedInvoice_D_HPP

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
} // namespace fatoora




namespace fatoora {
namespace capi {
    struct SignedInvoice;
} // namespace capi
} // namespace

namespace fatoora {
class SignedInvoice {
public:

  inline static diplomat::result<std::unique_ptr<fatoora::SignedInvoice>, std::unique_ptr<fatoora::BindingError>> from_xml(std::string_view value);

  inline static diplomat::result<std::unique_ptr<fatoora::SignedInvoice>, std::unique_ptr<fatoora::BindingError>> from_file(std::string_view value);

  /**
   * Read a signed invoice from its submission JSON, as version 0.5.0 or later wrote it,
   * here or with `fatoora invoice-request`. The invoice keeps the exact XML and passes the
   * same checks as signed XML. The UUID and the hash in the JSON must be those of the XML.
   * Changes that the invoice hash leaves out, such as other line endings or comments, are
   * not noticed.
   */
  inline static diplomat::result<std::unique_ptr<fatoora::SignedInvoice>, std::unique_ptr<fatoora::BindingError>> from_submission_json(std::string_view json);

  inline diplomat::result<std::unique_ptr<fatoora::InvoiceData>, std::unique_ptr<fatoora::BindingError>> data() const;

  inline diplomat::result<std::unique_ptr<fatoora::InvoiceTotals>, std::unique_ptr<fatoora::BindingError>> totals() const;

  /**
   * Fail unless the invoice has the position's counter and previous hash.
   *
   * The error has an issue for each value that differs. Nothing else is checked.
   */
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> ensure_chain_position(const fatoora::ChainPosition& position) const;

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
  inline diplomat::result<std::unique_ptr<fatoora::LocallyValidatedInvoice>, std::unique_ptr<fatoora::BindingError>> validate_for_issuance(const fatoora::ChainPosition& position, std::optional<std::string_view> evaluated_at) const;

  /**
   * The Base64 invoice hash, calculated from the signed XML on each call. It always
   * equals the stored hash, which needs no calculation.
   */
  inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> compute_invoice_hash() const;
  template<typename W>
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> compute_invoice_hash_write(W& writeable_output) const;

  /**
   * Deprecated: the former name of `compute_invoice_hash`.
   */
  inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> hash() const;
  template<typename W>
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> hash_write(W& writeable_output) const;

  inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> xml() const;
  template<typename W>
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> xml_write(W& writeable_output) const;

  inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> qr_code() const;
  template<typename W>
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> qr_code_write(W& writeable_output) const;

  inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> signature() const;
  template<typename W>
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> signature_write(W& writeable_output) const;

  /**
   * The public key of the signing certificate as Base64 DER text, not a `PublicKey`.
   */
  inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> public_key() const;
  template<typename W>
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> public_key_write(W& writeable_output) const;

  /**
   * The Base64 invoice hash stored in the signed XML. The next invoice needs it as its
   * previous invoice hash. Signing and reading signed XML fail unless it matches the
   * content. ZATCA's clearance does not change it.
   */
  inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> invoice_hash() const;
  template<typename W>
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> invoice_hash_write(W& writeable_output) const;

  inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> to_xml_base64() const;
  template<typename W>
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> to_xml_base64_write(W& writeable_output) const;

  /**
   * The JSON body that ZATCA receives when the invoice is reported, cleared or checked for
   * compliance: the invoice hash, the UUID and the exact signed XML in Base64. It has no
   * credentials, but it does contain the whole invoice, so do not log it. The order of the
   * fields and the spacing may change between versions of this library.
   */
  inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> to_submission_json() const;
  template<typename W>
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> to_submission_json_write(W& writeable_output) const;

  inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> issuer() const;
  template<typename W>
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> issuer_write(W& writeable_output) const;

  inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> serial() const;
  template<typename W>
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> serial_write(W& writeable_output) const;

  inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> cert_hash() const;
  template<typename W>
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> cert_hash_write(W& writeable_output) const;

  inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> signed_props_hash() const;
  template<typename W>
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> signed_props_hash_write(W& writeable_output) const;

  inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> signing_time() const;
  template<typename W>
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> signing_time_write(W& writeable_output) const;

  /**
   * Whether the invoice carries a ZATCA key signature.
   */
  inline diplomat::result<bool, std::unique_ptr<fatoora::BindingError>> zatca_key_signature_present() const;

  /**
   * Base64 signature value of the signing certificate, or null when absent.
   */
  inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> zatca_key_signature() const;
  template<typename W>
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> zatca_key_signature_write(W& writeable_output) const;

  inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> into_xml();
  template<typename W>
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> into_xml_write(W& writeable_output);

    inline const fatoora::capi::SignedInvoice* AsFFI() const;
    inline fatoora::capi::SignedInvoice* AsFFI();
    inline static const fatoora::SignedInvoice* FromFFI(const fatoora::capi::SignedInvoice* ptr);
    inline static fatoora::SignedInvoice* FromFFI(fatoora::capi::SignedInvoice* ptr);
    inline static void operator delete(void* ptr);
private:
    SignedInvoice() = delete;
    SignedInvoice(const fatoora::SignedInvoice&) = delete;
    SignedInvoice(fatoora::SignedInvoice&&) noexcept = delete;
    SignedInvoice operator=(const fatoora::SignedInvoice&) = delete;
    SignedInvoice operator=(fatoora::SignedInvoice&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // fatoora_SignedInvoice_D_HPP
