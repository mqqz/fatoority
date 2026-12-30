#ifndef _NATIVE_Xml_D_HPP
#define _NATIVE_Xml_D_HPP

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
namespace capi { struct Certificate; }
class Certificate;
namespace capi { struct PendingXmlSignature; }
class PendingXmlSignature;
namespace capi { struct ZatcaValidationReport; }
class ZatcaValidationReport;
} // namespace _native



namespace _native {
namespace capi {
    struct Xml;
} // namespace capi
} // namespace

namespace _native {
class Xml {
public:

  /**
   * Prepare invoice XML for an external signer (HSM, KMS, ...).
   */
  inline static _native::diplomat::result<std::unique_ptr<_native::PendingXmlSignature>, std::unique_ptr<_native::BindingError>> begin_signing(std::string_view xml, const _native::Certificate& certificate);

  /**
   * `begin_signing` at a time that you give (RFC 3339) instead of the time of the system
   * clock. The certificate must be valid at that time, and it is the signing time in
   * the invoice. For an application that decides with another clock, such as its
   * database, and for tests. JavaScript's `begin_signing` passes the time of the host,
   * because WASM has no clock.
   */
  inline static _native::diplomat::result<std::unique_ptr<_native::PendingXmlSignature>, std::unique_ptr<_native::BindingError>> begin_signing_at(std::string_view xml, const _native::Certificate& certificate, std::string_view signing_time);

  /**
   * Run the local ZATCA validation profile and return its owned report.
   *
   * Inspect `is_valid` before acceptance. Options default when absent;
   * `options_json` is limited to 4 KiB. Validation needs no configuration:
   * it mirrors the stateless core `Validator::validate_zatca`.
   */
  inline static _native::diplomat::result<std::unique_ptr<_native::ZatcaValidationReport>, std::unique_ptr<_native::BindingError>> validate_zatca(std::string_view xml, std::optional<std::string_view> options_json);

  /**
   * Check the XML against the UBL schema and business rules, mirroring core
   * `Validator::validate_xml`. Returns true or a validation error.
   */
  inline static _native::diplomat::result<bool, std::unique_ptr<_native::BindingError>> validate(std::string_view xml);

  /**
   * The Base64 invoice hash of invoice XML, signed or not. This is not a
   * checksum of the text: the signature and the QR code are left out. It does not
   * check the signature or the hash inside the invoice.
   */
  inline static _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> compute_invoice_hash(std::string_view xml);
  template<typename W>
  inline static _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> compute_invoice_hash_write(std::string_view xml, W& writeable_output);

  /**
   * Deprecated: the former name of `compute_invoice_hash`.
   */
  inline static _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> hash(std::string_view xml);
  template<typename W>
  inline static _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> hash_write(std::string_view xml, W& writeable_output);

    inline const _native::capi::Xml* AsFFI() const;
    inline _native::capi::Xml* AsFFI();
    inline static const _native::Xml* FromFFI(const _native::capi::Xml* ptr);
    inline static _native::Xml* FromFFI(_native::capi::Xml* ptr);
    inline static void operator delete(void* ptr);
private:
    Xml() = delete;
    Xml(const _native::Xml&) = delete;
    Xml(_native::Xml&&) noexcept = delete;
    Xml operator=(const _native::Xml&) = delete;
    Xml operator=(_native::Xml&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // _NATIVE_Xml_D_HPP
