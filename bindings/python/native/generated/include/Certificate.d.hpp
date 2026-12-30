#ifndef _NATIVE_Certificate_D_HPP
#define _NATIVE_Certificate_D_HPP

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
namespace capi { struct Certificate; }
class Certificate;
namespace capi { struct PublicKey; }
class PublicKey;
} // namespace _native



namespace _native {
namespace capi {
    struct Certificate;
} // namespace capi
} // namespace

namespace _native {
/**
 * One X.509 certificate, such as a ZATCA CSID.
 */
class Certificate {
public:

  inline static _native::diplomat::result<std::unique_ptr<_native::Certificate>, std::unique_ptr<_native::BindingError>> from_pem(std::string_view pem);

  inline static _native::diplomat::result<std::unique_ptr<_native::Certificate>, std::unique_ptr<_native::BindingError>> from_der(_native::diplomat::span<const uint8_t> der);

  /**
   * Read the certificate in a stored `binarySecurityToken`, which ZATCA encodes in
   * Base64 twice. Any other form is an error. With credentials, use their `certificate`.
   */
  inline static _native::diplomat::result<std::unique_ptr<_native::Certificate>, std::unique_ptr<_native::BindingError>> from_binary_security_token(std::string_view token);

  inline std::unique_ptr<_native::Bytes> to_der() const;

  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> to_pem() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> to_pem_write(W& writeable_output) const;

  /**
   * Subject distinguished name (RFC 4514).
   */
  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> subject() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> subject_write(W& writeable_output) const;

  /**
   * Issuer distinguished name (RFC 4514).
   */
  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> issuer() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> issuer_write(W& writeable_output) const;

  /**
   * Serial number in decimal.
   */
  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> serial_number() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> serial_number_write(W& writeable_output) const;

  /**
   * Start of the validity period, RFC 3339 in UTC.
   */
  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> not_before() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> not_before_write(W& writeable_output) const;

  /**
   * End of the validity period (inclusive), RFC 3339 in UTC.
   */
  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> not_after() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> not_after_write(W& writeable_output) const;

  /**
   * VAT registration number from the SAN directory name `UID`, if present.
   */
  inline std::optional<std::string> vat_number() const;
  template<typename W>
  inline std::optional<std::monostate> vat_number_write(W& writeable_output) const;

  /**
   * Invoice-type flags from the SAN directory name `title`, such as `1100`, if present.
   */
  inline std::optional<std::string> invoice_types() const;
  template<typename W>
  inline std::optional<std::monostate> invoice_types_write(W& writeable_output) const;

  inline bool permits_standard_invoices() const;

  inline bool permits_simplified_invoices() const;

  /**
   * The DER `SubjectPublicKeyInfo` of the key, whatever kind of key it is. Two
   * certificates have the same key when these bytes are the same. `public_key` only
   * reads a secp256k1 key; the certificate on a cleared invoice can have another kind.
   */
  inline std::unique_ptr<_native::Bytes> public_key_spki_der() const;

  /**
   * The public key. An error if it is not a secp256k1 key.
   */
  inline _native::diplomat::result<std::unique_ptr<_native::PublicKey>, std::unique_ptr<_native::BindingError>> public_key() const;

    inline const _native::capi::Certificate* AsFFI() const;
    inline _native::capi::Certificate* AsFFI();
    inline static const _native::Certificate* FromFFI(const _native::capi::Certificate* ptr);
    inline static _native::Certificate* FromFFI(_native::capi::Certificate* ptr);
    inline static void operator delete(void* ptr);
private:
    Certificate() = delete;
    Certificate(const _native::Certificate&) = delete;
    Certificate(_native::Certificate&&) noexcept = delete;
    Certificate operator=(const _native::Certificate&) = delete;
    Certificate operator=(_native::Certificate&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // _NATIVE_Certificate_D_HPP
