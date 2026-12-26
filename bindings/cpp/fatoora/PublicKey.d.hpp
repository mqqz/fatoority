#ifndef fatoora_PublicKey_D_HPP
#define fatoora_PublicKey_D_HPP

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
namespace capi { struct Bytes; }
class Bytes;
namespace capi { struct PublicKey; }
class PublicKey;
} // namespace fatoora




namespace fatoora {
namespace capi {
    struct PublicKey;
} // namespace capi
} // namespace

namespace fatoora {
/**
 * A secp256k1 public key, from a certificate or for building a CSR for an external key.
 */
class PublicKey {
public:

  /**
   * DER `SubjectPublicKeyInfo`, as returned by AWS KMS.
   */
  inline static diplomat::result<std::unique_ptr<fatoora::PublicKey>, std::unique_ptr<fatoora::BindingError>> from_spki_der(diplomat::span<const uint8_t> der);

  /**
   * PEM `SubjectPublicKeyInfo` (`BEGIN PUBLIC KEY`).
   */
  inline static diplomat::result<std::unique_ptr<fatoora::PublicKey>, std::unique_ptr<fatoora::BindingError>> from_spki_pem(std::string_view pem);

  /**
   * SEC1 point, uncompressed (65 bytes) or compressed (33 bytes).
   */
  inline static diplomat::result<std::unique_ptr<fatoora::PublicKey>, std::unique_ptr<fatoora::BindingError>> from_sec1(diplomat::span<const uint8_t> point);

  /**
   * DER `SubjectPublicKeyInfo`. Two keys are the same when these bytes are.
   */
  inline std::unique_ptr<fatoora::Bytes> to_spki_der() const;

  /**
   * PEM `SubjectPublicKeyInfo` (`BEGIN PUBLIC KEY`).
   */
  inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> to_spki_pem() const;
  template<typename W>
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> to_spki_pem_write(W& writeable_output) const;

  /**
   * Uncompressed SEC1 point: the byte 4, then X and Y (65 bytes).
   */
  inline std::unique_ptr<fatoora::Bytes> to_sec1() const;

    inline const fatoora::capi::PublicKey* AsFFI() const;
    inline fatoora::capi::PublicKey* AsFFI();
    inline static const fatoora::PublicKey* FromFFI(const fatoora::capi::PublicKey* ptr);
    inline static fatoora::PublicKey* FromFFI(fatoora::capi::PublicKey* ptr);
    inline static void operator delete(void* ptr);
private:
    PublicKey() = delete;
    PublicKey(const fatoora::PublicKey&) = delete;
    PublicKey(fatoora::PublicKey&&) noexcept = delete;
    PublicKey operator=(const fatoora::PublicKey&) = delete;
    PublicKey operator=(fatoora::PublicKey&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // fatoora_PublicKey_D_HPP
