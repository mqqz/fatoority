#ifndef fatoora_Xml_D_HPP
#define fatoora_Xml_D_HPP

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
namespace capi { struct Certificate; }
class Certificate;
namespace capi { struct PendingXmlSignature; }
class PendingXmlSignature;
namespace capi { struct ZatcaValidationReport; }
class ZatcaValidationReport;
} // namespace fatoora




namespace fatoora {
namespace capi {
    struct Xml;
} // namespace capi
} // namespace

namespace fatoora {
class Xml {
public:

  /**
   * Prepare invoice XML for an external signer (HSM, KMS, ...).
   */
  inline static diplomat::result<std::unique_ptr<fatoora::PendingXmlSignature>, std::unique_ptr<fatoora::BindingError>> begin_signing(std::string_view xml, const fatoora::Certificate& certificate);

  /**
   * `begin_signing` at a time that you give (RFC 3339) instead of the time of the system
   * clock. The certificate must be valid at that time, and it is the signing time in
   * the invoice. For an application that decides with another clock, such as its
   * database, and for tests. JavaScript's `begin_signing` passes the time of the host,
   * because WASM has no clock.
   */
  inline static diplomat::result<std::unique_ptr<fatoora::PendingXmlSignature>, std::unique_ptr<fatoora::BindingError>> begin_signing_at(std::string_view xml, const fatoora::Certificate& certificate, std::string_view signing_time);

  /**
   * Run the local ZATCA validation profile and return its owned report.
   *
   * Inspect `is_valid` before acceptance. Options default when absent;
   * `options_json` is limited to 4 KiB. Validation needs no configuration:
   * it mirrors the stateless core `Validator::validate_zatca`.
   */
  inline static diplomat::result<std::unique_ptr<fatoora::ZatcaValidationReport>, std::unique_ptr<fatoora::BindingError>> validate_zatca(std::string_view xml, std::optional<std::string_view> options_json);

  /**
   * `validate_zatca` with the options as arguments instead of JSON.
   *
   * `previous_invoice_hash` is the hash of the invoice before this one: without it the
   * stage that needs it reports `ContextRequired`, and the report is incomplete.
   * `evaluated_at` is the RFC 3339 time for the time-dependent rules, now if absent.
   */
  inline static diplomat::result<std::unique_ptr<fatoora::ZatcaValidationReport>, std::unique_ptr<fatoora::BindingError>> validate_zatca_with_previous_invoice_hash(std::string_view xml, std::optional<std::string_view> previous_invoice_hash, std::optional<std::string_view> evaluated_at);

  /**
   * Check the XML against the UBL schema and business rules, mirroring core
   * `Validator::validate_xml`. Returns true or a validation error.
   */
  inline static diplomat::result<bool, std::unique_ptr<fatoora::BindingError>> validate(std::string_view xml);

  /**
   * The Base64 invoice hash of invoice XML, signed or not. This is not a
   * checksum of the text: the signature and the QR code are left out. It does not
   * check the signature or the hash inside the invoice.
   */
  inline static diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> compute_invoice_hash(std::string_view xml);
  template<typename W>
  inline static diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> compute_invoice_hash_write(std::string_view xml, W& writeable_output);

  /**
   * Deprecated: the former name of `compute_invoice_hash`.
   */
  inline static diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> hash(std::string_view xml);
  template<typename W>
  inline static diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> hash_write(std::string_view xml, W& writeable_output);

    inline const fatoora::capi::Xml* AsFFI() const;
    inline fatoora::capi::Xml* AsFFI();
    inline static const fatoora::Xml* FromFFI(const fatoora::capi::Xml* ptr);
    inline static fatoora::Xml* FromFFI(fatoora::capi::Xml* ptr);
    inline static void operator delete(void* ptr);
private:
    Xml() = delete;
    Xml(const fatoora::Xml&) = delete;
    Xml(fatoora::Xml&&) noexcept = delete;
    Xml operator=(const fatoora::Xml&) = delete;
    Xml operator=(fatoora::Xml&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // fatoora_Xml_D_HPP
