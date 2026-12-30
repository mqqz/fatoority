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
namespace capi { struct Bytes; }
class Bytes;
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
 * A secp256k1 public key, from a certificate or for building a CSR for an external key.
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

  /**
   * DER `SubjectPublicKeyInfo`. Two keys are the same when these bytes are.
   */
  inline std::unique_ptr<_native::Bytes> to_spki_der() const;

  /**
   * PEM `SubjectPublicKeyInfo` (`BEGIN PUBLIC KEY`).
   */
  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> to_spki_pem() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> to_spki_pem_write(W& writeable_output) const;

  /**
   * Uncompressed SEC1 point: the byte 4, then X and Y (65 bytes).
   */
  inline std::unique_ptr<_native::Bytes> to_sec1() const;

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
