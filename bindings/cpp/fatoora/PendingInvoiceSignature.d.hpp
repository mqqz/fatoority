#ifndef fatoora_PendingInvoiceSignature_D_HPP
#define fatoora_PendingInvoiceSignature_D_HPP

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
namespace capi { struct SignedInvoice; }
class SignedInvoice;
} // namespace fatoora




namespace fatoora {
namespace capi {
    struct PendingInvoiceSignature;
} // namespace capi
} // namespace

namespace fatoora {
/**
 * An invoice prepared for an external signer. Sign `prehash` as-is, then finish.
 */
class PendingInvoiceSignature {
public:

  /**
   * The exact 32 bytes to sign with ECDSA secp256k1. Do not hash them again.
   */
  inline diplomat::span<const uint8_t> prehash() const DIPLOMAT_LIFETIME_BOUND;

  /**
   * Finish with a DER ECDSA signature. Consumes the pending signature, even on failure.
   */
  inline diplomat::result<std::unique_ptr<fatoora::SignedInvoice>, std::unique_ptr<fatoora::BindingError>> finish_der(diplomat::span<const uint8_t> signature);

  /**
   * Finish with a raw 64-byte `r ‖ s` signature. Consumes the pending signature, even on failure.
   */
  inline diplomat::result<std::unique_ptr<fatoora::SignedInvoice>, std::unique_ptr<fatoora::BindingError>> finish_raw(diplomat::span<const uint8_t> signature);

    inline const fatoora::capi::PendingInvoiceSignature* AsFFI() const;
    inline fatoora::capi::PendingInvoiceSignature* AsFFI();
    inline static const fatoora::PendingInvoiceSignature* FromFFI(const fatoora::capi::PendingInvoiceSignature* ptr);
    inline static fatoora::PendingInvoiceSignature* FromFFI(fatoora::capi::PendingInvoiceSignature* ptr);
    inline static void operator delete(void* ptr);
private:
    PendingInvoiceSignature() = delete;
    PendingInvoiceSignature(const fatoora::PendingInvoiceSignature&) = delete;
    PendingInvoiceSignature(fatoora::PendingInvoiceSignature&&) noexcept = delete;
    PendingInvoiceSignature operator=(const fatoora::PendingInvoiceSignature&) = delete;
    PendingInvoiceSignature operator=(fatoora::PendingInvoiceSignature&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // fatoora_PendingInvoiceSignature_D_HPP
