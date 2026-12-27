#ifndef _NATIVE_Csr_D_HPP
#define _NATIVE_Csr_D_HPP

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
namespace capi { struct BytesList; }
class BytesList;
namespace capi { struct Csr; }
class Csr;
namespace capi { struct PublicKey; }
class PublicKey;
} // namespace _native



namespace _native {
namespace capi {
    struct Csr;
} // namespace capi
} // namespace

namespace _native {
class Csr {
public:

  inline static _native::diplomat::result<std::unique_ptr<_native::Csr>, std::unique_ptr<_native::BindingError>> from_der(_native::diplomat::span<const uint8_t> der);

  /**
   * Read a certificate request from PEM text (`BEGIN CERTIFICATE REQUEST`).
   */
  inline static _native::diplomat::result<std::unique_ptr<_native::Csr>, std::unique_ptr<_native::BindingError>> from_pem(std::string_view pem);

  inline _native::diplomat::result<std::unique_ptr<_native::Bytes>, std::unique_ptr<_native::BindingError>> to_der() const;

  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> to_pem() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> to_pem_write(W& writeable_output) const;

  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> to_base64() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> to_base64_write(W& writeable_output) const;

  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> to_pem_base64() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> to_pem_base64_write(W& writeable_output) const;

  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> subject_string() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> subject_string_write(W& writeable_output) const;

  inline _native::diplomat::result<std::unique_ptr<_native::BytesList>, std::unique_ptr<_native::BindingError>> extension_values_der() const;

  /**
   * The public key that the request asks a certificate for. Compare it with the public
   * key of your signing key before you send a request that you saved: a one-time
   * password is used up by the request. An error if it is not a secp256k1 key.
   */
  inline _native::diplomat::result<std::unique_ptr<_native::PublicKey>, std::unique_ptr<_native::BindingError>> public_key() const;

  /**
   * Checks that the request is signed by the private key of its public key. Reading a
   * request from DER or PEM does not check this. An error if the request was changed,
   * cut or signed with another key. It does not check the fields.
   */
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> verify() const;

    inline const _native::capi::Csr* AsFFI() const;
    inline _native::capi::Csr* AsFFI();
    inline static const _native::Csr* FromFFI(const _native::capi::Csr* ptr);
    inline static _native::Csr* FromFFI(_native::capi::Csr* ptr);
    inline static void operator delete(void* ptr);
private:
    Csr() = delete;
    Csr(const _native::Csr&) = delete;
    Csr(_native::Csr&&) noexcept = delete;
    Csr operator=(const _native::Csr&) = delete;
    Csr operator=(_native::Csr&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // _NATIVE_Csr_D_HPP
