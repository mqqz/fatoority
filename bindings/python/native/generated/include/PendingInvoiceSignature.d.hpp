#ifndef _NATIVE_PendingInvoiceSignature_D_HPP
#define _NATIVE_PendingInvoiceSignature_D_HPP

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
namespace capi { struct Bytes; }
class Bytes;
namespace capi { struct SignedInvoice; }
class SignedInvoice;
} // namespace _native



namespace _native {
namespace capi {
    struct PendingInvoiceSignature;
} // namespace capi
} // namespace

namespace _native {
/**
 * An invoice prepared for an external signer. Sign `prehash` as-is, then finish.
 */
class PendingInvoiceSignature {
public:

  inline std::unique_ptr<_native::Bytes> prehash_bytes() const;

  /**
   * Finish with a DER ECDSA signature. Consumes the pending signature, even on failure.
   */
  inline _native::diplomat::result<std::unique_ptr<_native::SignedInvoice>, std::unique_ptr<_native::BindingError>> finish_der(_native::diplomat::span<const uint8_t> signature);

  /**
   * Finish with a raw 64-byte `r ‖ s` signature. Consumes the pending signature, even on failure.
   */
  inline _native::diplomat::result<std::unique_ptr<_native::SignedInvoice>, std::unique_ptr<_native::BindingError>> finish_raw(_native::diplomat::span<const uint8_t> signature);

    inline const _native::capi::PendingInvoiceSignature* AsFFI() const;
    inline _native::capi::PendingInvoiceSignature* AsFFI();
    inline static const _native::PendingInvoiceSignature* FromFFI(const _native::capi::PendingInvoiceSignature* ptr);
    inline static _native::PendingInvoiceSignature* FromFFI(_native::capi::PendingInvoiceSignature* ptr);
    inline static void operator delete(void* ptr);
private:
    PendingInvoiceSignature() = delete;
    PendingInvoiceSignature(const _native::PendingInvoiceSignature&) = delete;
    PendingInvoiceSignature(_native::PendingInvoiceSignature&&) noexcept = delete;
    PendingInvoiceSignature operator=(const _native::PendingInvoiceSignature&) = delete;
    PendingInvoiceSignature operator=(_native::PendingInvoiceSignature&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // _NATIVE_PendingInvoiceSignature_D_HPP
