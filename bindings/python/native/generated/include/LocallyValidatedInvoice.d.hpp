#ifndef _NATIVE_LocallyValidatedInvoice_D_HPP
#define _NATIVE_LocallyValidatedInvoice_D_HPP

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
namespace capi { struct SignedInvoice; }
class SignedInvoice;
namespace capi { struct ZatcaFinding; }
class ZatcaFinding;
namespace capi { struct ZatcaValidationReport; }
class ZatcaValidationReport;
} // namespace _native



namespace _native {
namespace capi {
    struct LocallyValidatedInvoice;
} // namespace capi
} // namespace

namespace _native {
/**
 * A signed invoice that passed the local checks before issuance, with its evidence.
 *
 * Only that validation creates one; it cannot be built from a report. It does not mean
 * that ZATCA accepted or cleared the invoice, that the certificate is trusted or not
 * revoked, or that no other invoice took the same chain position.
 */
class LocallyValidatedInvoice {
public:

  /**
   * The invoice that was checked, with exactly the same XML.
   */
  inline std::unique_ptr<_native::SignedInvoice> invoice() const;

  /**
   * The report of the ZATCA profile, which is always valid here. It has the profile and
   * the evaluation time.
   */
  inline std::unique_ptr<_native::ZatcaValidationReport> report() const;

  inline size_t warnings_len() const;

  /**
   * The warning at `index`: those of the report, then those about the certificate.
   */
  inline _native::diplomat::result<std::unique_ptr<_native::ZatcaFinding>, std::unique_ptr<_native::BindingError>> warning(size_t index) const;

    inline const _native::capi::LocallyValidatedInvoice* AsFFI() const;
    inline _native::capi::LocallyValidatedInvoice* AsFFI();
    inline static const _native::LocallyValidatedInvoice* FromFFI(const _native::capi::LocallyValidatedInvoice* ptr);
    inline static _native::LocallyValidatedInvoice* FromFFI(_native::capi::LocallyValidatedInvoice* ptr);
    inline static void operator delete(void* ptr);
private:
    LocallyValidatedInvoice() = delete;
    LocallyValidatedInvoice(const _native::LocallyValidatedInvoice&) = delete;
    LocallyValidatedInvoice(_native::LocallyValidatedInvoice&&) noexcept = delete;
    LocallyValidatedInvoice operator=(const _native::LocallyValidatedInvoice&) = delete;
    LocallyValidatedInvoice operator=(_native::LocallyValidatedInvoice&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // _NATIVE_LocallyValidatedInvoice_D_HPP
