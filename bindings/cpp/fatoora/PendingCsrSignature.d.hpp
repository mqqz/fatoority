#ifndef fatoora_PendingCsrSignature_D_HPP
#define fatoora_PendingCsrSignature_D_HPP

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
namespace capi { struct Csr; }
class Csr;
} // namespace fatoora




namespace fatoora {
namespace capi {
    struct PendingCsrSignature;
} // namespace capi
} // namespace

namespace fatoora {
/**
 * A CSR prepared for an external signer. Sign `prehash` as-is, then finish.
 */
class PendingCsrSignature {
public:

  /**
   * The exact 32 bytes to sign with ECDSA secp256k1. Do not hash them again.
   */
  inline diplomat::span<const uint8_t> prehash() const DIPLOMAT_LIFETIME_BOUND;

  /**
   * Finish with a DER ECDSA signature. Consumes the pending signature, even on failure.
   */
  inline diplomat::result<std::unique_ptr<fatoora::Csr>, std::unique_ptr<fatoora::BindingError>> finish_der(diplomat::span<const uint8_t> signature);

  /**
   * Finish with a raw 64-byte `r ‖ s` signature. Consumes the pending signature, even on failure.
   */
  inline diplomat::result<std::unique_ptr<fatoora::Csr>, std::unique_ptr<fatoora::BindingError>> finish_raw(diplomat::span<const uint8_t> signature);

    inline const fatoora::capi::PendingCsrSignature* AsFFI() const;
    inline fatoora::capi::PendingCsrSignature* AsFFI();
    inline static const fatoora::PendingCsrSignature* FromFFI(const fatoora::capi::PendingCsrSignature* ptr);
    inline static fatoora::PendingCsrSignature* FromFFI(fatoora::capi::PendingCsrSignature* ptr);
    inline static void operator delete(void* ptr);
private:
    PendingCsrSignature() = delete;
    PendingCsrSignature(const fatoora::PendingCsrSignature&) = delete;
    PendingCsrSignature(fatoora::PendingCsrSignature&&) noexcept = delete;
    PendingCsrSignature operator=(const fatoora::PendingCsrSignature&) = delete;
    PendingCsrSignature operator=(fatoora::PendingCsrSignature&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // fatoora_PendingCsrSignature_D_HPP
