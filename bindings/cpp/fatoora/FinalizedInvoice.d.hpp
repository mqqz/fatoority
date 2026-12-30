#ifndef fatoora_FinalizedInvoice_D_HPP
#define fatoora_FinalizedInvoice_D_HPP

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
namespace capi { struct ChainPosition; }
class ChainPosition;
namespace capi { struct FinalizedInvoice; }
class FinalizedInvoice;
namespace capi { struct InvoiceData; }
class InvoiceData;
namespace capi { struct InvoiceTotals; }
class InvoiceTotals;
namespace capi { struct PendingInvoiceSignature; }
class PendingInvoiceSignature;
} // namespace fatoora




namespace fatoora {
namespace capi {
    struct FinalizedInvoice;
} // namespace capi
} // namespace

namespace fatoora {
class FinalizedInvoice {
public:

  inline static diplomat::result<std::unique_ptr<fatoora::FinalizedInvoice>, std::unique_ptr<fatoora::BindingError>> from_xml(std::string_view value);

  inline static diplomat::result<std::unique_ptr<fatoora::FinalizedInvoice>, std::unique_ptr<fatoora::BindingError>> from_file(std::string_view value);

  inline diplomat::result<std::unique_ptr<fatoora::InvoiceData>, std::unique_ptr<fatoora::BindingError>> data() const;

  inline diplomat::result<std::unique_ptr<fatoora::InvoiceTotals>, std::unique_ptr<fatoora::BindingError>> totals() const;

  /**
   * Fail unless the invoice has the position's counter and previous hash.
   *
   * The error has an issue for each value that differs. Nothing else is checked.
   */
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> ensure_chain_position(const fatoora::ChainPosition& position) const;

  /**
   * The Base64 invoice hash of this invoice's XML, calculated on each call. Signing does
   * not change it. For an invoice read from XML, this is the hash of the XML written
   * again, which can differ from the hash of the source text.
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

  /**
   * Prepare the invoice for an external signer (HSM, KMS, ...). The invoice stays usable.
   */
  inline diplomat::result<std::unique_ptr<fatoora::PendingInvoiceSignature>, std::unique_ptr<fatoora::BindingError>> begin_signing(const fatoora::Certificate& certificate) const;

  /**
   * `begin_signing` at a time that you give (RFC 3339) instead of the time of the system
   * clock. The certificate must be valid at that time, and it is the signing time in
   * the invoice. For an application that decides with another clock, such as its
   * database, and for tests. JavaScript's `begin_signing` passes the time of the host,
   * because WASM has no clock.
   */
  inline diplomat::result<std::unique_ptr<fatoora::PendingInvoiceSignature>, std::unique_ptr<fatoora::BindingError>> begin_signing_at(const fatoora::Certificate& certificate, std::string_view signing_time) const;

    inline const fatoora::capi::FinalizedInvoice* AsFFI() const;
    inline fatoora::capi::FinalizedInvoice* AsFFI();
    inline static const fatoora::FinalizedInvoice* FromFFI(const fatoora::capi::FinalizedInvoice* ptr);
    inline static fatoora::FinalizedInvoice* FromFFI(fatoora::capi::FinalizedInvoice* ptr);
    inline static void operator delete(void* ptr);
private:
    FinalizedInvoice() = delete;
    FinalizedInvoice(const fatoora::FinalizedInvoice&) = delete;
    FinalizedInvoice(fatoora::FinalizedInvoice&&) noexcept = delete;
    FinalizedInvoice operator=(const fatoora::FinalizedInvoice&) = delete;
    FinalizedInvoice operator=(fatoora::FinalizedInvoice&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // fatoora_FinalizedInvoice_D_HPP
