#ifndef _NATIVE_PendingXmlSignature_D_HPP
#define _NATIVE_PendingXmlSignature_D_HPP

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
} // namespace _native



namespace _native {
namespace capi {
    struct PendingXmlSignature;
} // namespace capi
} // namespace

namespace _native {
/**
 * Invoice XML prepared for an external signer. Sign `prehash` as-is, then finish.
 */
class PendingXmlSignature {
public:

  inline std::unique_ptr<_native::Bytes> prehash_bytes() const;

  /**
   * Finish with a DER ECDSA signature and return the signed XML. Consumes the pending signature.
   */
  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> finish_der(_native::diplomat::span<const uint8_t> signature);
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> finish_der_write(_native::diplomat::span<const uint8_t> signature, W& writeable_output);

  /**
   * Finish with a raw 64-byte `r ‖ s` signature and return the signed XML. Consumes the pending signature.
   */
  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> finish_raw(_native::diplomat::span<const uint8_t> signature);
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> finish_raw_write(_native::diplomat::span<const uint8_t> signature, W& writeable_output);

    inline const _native::capi::PendingXmlSignature* AsFFI() const;
    inline _native::capi::PendingXmlSignature* AsFFI();
    inline static const _native::PendingXmlSignature* FromFFI(const _native::capi::PendingXmlSignature* ptr);
    inline static _native::PendingXmlSignature* FromFFI(_native::capi::PendingXmlSignature* ptr);
    inline static void operator delete(void* ptr);
private:
    PendingXmlSignature() = delete;
    PendingXmlSignature(const _native::PendingXmlSignature&) = delete;
    PendingXmlSignature(_native::PendingXmlSignature&&) noexcept = delete;
    PendingXmlSignature operator=(const _native::PendingXmlSignature&) = delete;
    PendingXmlSignature operator=(_native::PendingXmlSignature&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // _NATIVE_PendingXmlSignature_D_HPP
