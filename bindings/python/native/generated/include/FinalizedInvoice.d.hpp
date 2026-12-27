#ifndef _NATIVE_FinalizedInvoice_D_HPP
#define _NATIVE_FinalizedInvoice_D_HPP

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
} // namespace _native



namespace _native {
namespace capi {
    struct FinalizedInvoice;
} // namespace capi
} // namespace

namespace _native {
class FinalizedInvoice {
public:

  inline static _native::diplomat::result<std::unique_ptr<_native::FinalizedInvoice>, std::unique_ptr<_native::BindingError>> from_xml(std::string_view value);

  inline static _native::diplomat::result<std::unique_ptr<_native::FinalizedInvoice>, std::unique_ptr<_native::BindingError>> from_file(std::string_view value);

  inline _native::diplomat::result<std::unique_ptr<_native::InvoiceData>, std::unique_ptr<_native::BindingError>> data() const;

  inline _native::diplomat::result<std::unique_ptr<_native::InvoiceTotals>, std::unique_ptr<_native::BindingError>> totals() const;

  /**
   * Fail unless the invoice has the position's counter and previous hash.
   *
   * The error has an issue for each value that differs. Nothing else is checked.
   */
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> ensure_chain_position(const _native::ChainPosition& position) const;

  /**
   * The Base64 invoice hash of this invoice's XML, calculated on each call. Signing does
   * not change it. For an invoice read from XML, this is the hash of the XML written
   * again, which can differ from the hash of the source text.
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

  /**
   * Prepare the invoice for an external signer (HSM, KMS, ...). The invoice stays usable.
   */
  inline _native::diplomat::result<std::unique_ptr<_native::PendingInvoiceSignature>, std::unique_ptr<_native::BindingError>> begin_signing(const _native::Certificate& certificate) const;

  /**
   * `begin_signing` at a time that you give (RFC 3339) instead of the time of the system
   * clock. The certificate must be valid at that time, and it is the signing time in
   * the invoice. For an application that decides with another clock, such as its
   * database, and for tests. JavaScript's `begin_signing` passes the time of the host,
   * because WASM has no clock.
   */
  inline _native::diplomat::result<std::unique_ptr<_native::PendingInvoiceSignature>, std::unique_ptr<_native::BindingError>> begin_signing_at(const _native::Certificate& certificate, std::string_view signing_time) const;

    inline const _native::capi::FinalizedInvoice* AsFFI() const;
    inline _native::capi::FinalizedInvoice* AsFFI();
    inline static const _native::FinalizedInvoice* FromFFI(const _native::capi::FinalizedInvoice* ptr);
    inline static _native::FinalizedInvoice* FromFFI(_native::capi::FinalizedInvoice* ptr);
    inline static void operator delete(void* ptr);
private:
    FinalizedInvoice() = delete;
    FinalizedInvoice(const _native::FinalizedInvoice&) = delete;
    FinalizedInvoice(_native::FinalizedInvoice&&) noexcept = delete;
    FinalizedInvoice operator=(const _native::FinalizedInvoice&) = delete;
    FinalizedInvoice operator=(_native::FinalizedInvoice&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // _NATIVE_FinalizedInvoice_D_HPP
