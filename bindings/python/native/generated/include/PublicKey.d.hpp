#ifndef _NATIVE_PublicKey_D_HPP
#define _NATIVE_PublicKey_D_HPP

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
namespace capi { struct PublicKey; }
class PublicKey;
} // namespace _native



namespace _native {
namespace capi {
    struct PublicKey;
} // namespace capi
} // namespace

namespace _native {
/**
 * A secp256k1 public key, for building a CSR for an external key.
 */
class PublicKey {
public:

  /**
   * DER `SubjectPublicKeyInfo`, as returned by AWS KMS.
   */
  inline static _native::diplomat::result<std::unique_ptr<_native::PublicKey>, std::unique_ptr<_native::BindingError>> from_spki_der(_native::diplomat::span<const uint8_t> der);

  /**
   * PEM `SubjectPublicKeyInfo` (`BEGIN PUBLIC KEY`).
   */
  inline static _native::diplomat::result<std::unique_ptr<_native::PublicKey>, std::unique_ptr<_native::BindingError>> from_spki_pem(std::string_view pem);

  /**
   * SEC1 point, uncompressed (65 bytes) or compressed (33 bytes).
   */
  inline static _native::diplomat::result<std::unique_ptr<_native::PublicKey>, std::unique_ptr<_native::BindingError>> from_sec1(_native::diplomat::span<const uint8_t> point);

    inline const _native::capi::PublicKey* AsFFI() const;
    inline _native::capi::PublicKey* AsFFI();
    inline static const _native::PublicKey* FromFFI(const _native::capi::PublicKey* ptr);
    inline static _native::PublicKey* FromFFI(_native::capi::PublicKey* ptr);
    inline static void operator delete(void* ptr);
private:
    PublicKey() = delete;
    PublicKey(const _native::PublicKey&) = delete;
    PublicKey(_native::PublicKey&&) noexcept = delete;
    PublicKey operator=(const _native::PublicKey&) = delete;
    PublicKey operator=(_native::PublicKey&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // _NATIVE_PublicKey_D_HPP
