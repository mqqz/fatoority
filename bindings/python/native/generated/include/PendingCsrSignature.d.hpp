#ifndef _NATIVE_PendingCsrSignature_D_HPP
#define _NATIVE_PendingCsrSignature_D_HPP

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
namespace capi { struct Csr; }
class Csr;
} // namespace _native



namespace _native {
namespace capi {
    struct PendingCsrSignature;
} // namespace capi
} // namespace

namespace _native {
/**
 * A CSR prepared for an external signer. Sign `prehash` as-is, then finish.
 */
class PendingCsrSignature {
public:

  inline std::unique_ptr<_native::Bytes> prehash_bytes() const;

  /**
   * Finish with a DER ECDSA signature. Consumes the pending signature, even on failure.
   */
  inline _native::diplomat::result<std::unique_ptr<_native::Csr>, std::unique_ptr<_native::BindingError>> finish_der(_native::diplomat::span<const uint8_t> signature);

  /**
   * Finish with a raw 64-byte `r ‖ s` signature. Consumes the pending signature, even on failure.
   */
  inline _native::diplomat::result<std::unique_ptr<_native::Csr>, std::unique_ptr<_native::BindingError>> finish_raw(_native::diplomat::span<const uint8_t> signature);

    inline const _native::capi::PendingCsrSignature* AsFFI() const;
    inline _native::capi::PendingCsrSignature* AsFFI();
    inline static const _native::PendingCsrSignature* FromFFI(const _native::capi::PendingCsrSignature* ptr);
    inline static _native::PendingCsrSignature* FromFFI(_native::capi::PendingCsrSignature* ptr);
    inline static void operator delete(void* ptr);
private:
    PendingCsrSignature() = delete;
    PendingCsrSignature(const _native::PendingCsrSignature&) = delete;
    PendingCsrSignature(_native::PendingCsrSignature&&) noexcept = delete;
    PendingCsrSignature operator=(const _native::PendingCsrSignature&) = delete;
    PendingCsrSignature operator=(_native::PendingCsrSignature&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // _NATIVE_PendingCsrSignature_D_HPP
