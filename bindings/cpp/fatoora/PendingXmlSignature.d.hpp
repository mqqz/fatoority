#ifndef fatoora_PendingXmlSignature_D_HPP
#define fatoora_PendingXmlSignature_D_HPP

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
} // namespace fatoora




namespace fatoora {
namespace capi {
    struct PendingXmlSignature;
} // namespace capi
} // namespace

namespace fatoora {
/**
 * Invoice XML prepared for an external signer. Sign `prehash` as-is, then finish.
 */
class PendingXmlSignature {
public:

  /**
   * The exact 32 bytes to sign with ECDSA secp256k1. Do not hash them again.
   */
  inline diplomat::span<const uint8_t> prehash() const DIPLOMAT_LIFETIME_BOUND;

  /**
   * Finish with a DER ECDSA signature and return the signed XML. Consumes the pending signature.
   */
  inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> finish_der(diplomat::span<const uint8_t> signature);
  template<typename W>
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> finish_der_write(diplomat::span<const uint8_t> signature, W& writeable_output);

  /**
   * Finish with a raw 64-byte `r ‖ s` signature and return the signed XML. Consumes the pending signature.
   */
  inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> finish_raw(diplomat::span<const uint8_t> signature);
  template<typename W>
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> finish_raw_write(diplomat::span<const uint8_t> signature, W& writeable_output);

    inline const fatoora::capi::PendingXmlSignature* AsFFI() const;
    inline fatoora::capi::PendingXmlSignature* AsFFI();
    inline static const fatoora::PendingXmlSignature* FromFFI(const fatoora::capi::PendingXmlSignature* ptr);
    inline static fatoora::PendingXmlSignature* FromFFI(fatoora::capi::PendingXmlSignature* ptr);
    inline static void operator delete(void* ptr);
private:
    PendingXmlSignature() = delete;
    PendingXmlSignature(const fatoora::PendingXmlSignature&) = delete;
    PendingXmlSignature(fatoora::PendingXmlSignature&&) noexcept = delete;
    PendingXmlSignature operator=(const fatoora::PendingXmlSignature&) = delete;
    PendingXmlSignature operator=(fatoora::PendingXmlSignature&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // fatoora_PendingXmlSignature_D_HPP
