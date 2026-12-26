#ifndef _NATIVE_ChainPosition_D_HPP
#define _NATIVE_ChainPosition_D_HPP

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
namespace capi { struct FinalizedInvoice; }
class FinalizedInvoice;
namespace capi { struct SignedInvoice; }
class SignedInvoice;
} // namespace _native



namespace _native {
namespace capi {
    struct ChainPosition;
} // namespace capi
} // namespace

namespace _native {
/**
 * The invoice counter and previous invoice hash that an invoice must have.
 *
 * Each device numbers its invoices from 1 and puts the hash of the invoice before
 * into every new one. All its documents share this chain, credit and debit notes
 * too, and a rejected document keeps its place.
 *
 * Nothing is stored here: save the counter and hash of each invoice you issue,
 * and lock them while you issue the next one.
 */
class ChainPosition {
public:

  /**
   * The position of a device's first invoice: counter 1 and the fixed initial hash.
   */
  inline static std::unique_ptr<_native::ChainPosition> first();

  /**
   * The position after the invoice with this counter and hash.
   *
   * Pass the last invoice the device issued, even if it was rejected. Fails if
   * the counter is zero or has no successor, or if the hash is not the Base64 of
   * a 32-byte SHA-256 digest.
   */
  inline static _native::diplomat::result<std::unique_ptr<_native::ChainPosition>, std::unique_ptr<_native::BindingError>> after(uint64_t previous_counter, std::string_view previous_hash);

  /**
   * The position after a signed invoice.
   *
   * Fails if its counter is zero or has no successor.
   */
  inline static _native::diplomat::result<std::unique_ptr<_native::ChainPosition>, std::unique_ptr<_native::BindingError>> after_invoice(const _native::SignedInvoice& previous);

  /**
   * The invoice counter value (ICV) of the invoice at this position.
   */
  inline uint64_t invoice_counter() const;

  /**
   * The previous invoice hash (PIH) of the invoice at this position.
   */
  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> previous_invoice_hash() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> previous_invoice_hash_write(W& writeable_output) const;

  /**
   * Check that an unsigned invoice has this counter and this previous hash.
   *
   * Fails with an issue for each value that differs. Nothing else is checked.
   */
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> check_finalized(const _native::FinalizedInvoice& invoice) const;

  /**
   * Check that a signed invoice has this counter and this previous hash.
   *
   * Fails with an issue for each value that differs. Nothing else is checked.
   */
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> check_signed(const _native::SignedInvoice& invoice) const;

    inline const _native::capi::ChainPosition* AsFFI() const;
    inline _native::capi::ChainPosition* AsFFI();
    inline static const _native::ChainPosition* FromFFI(const _native::capi::ChainPosition* ptr);
    inline static _native::ChainPosition* FromFFI(_native::capi::ChainPosition* ptr);
    inline static void operator delete(void* ptr);
private:
    ChainPosition() = delete;
    ChainPosition(const _native::ChainPosition&) = delete;
    ChainPosition(_native::ChainPosition&&) noexcept = delete;
    ChainPosition operator=(const _native::ChainPosition&) = delete;
    ChainPosition operator=(_native::ChainPosition&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // _NATIVE_ChainPosition_D_HPP
