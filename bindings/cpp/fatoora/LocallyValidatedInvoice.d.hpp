#ifndef fatoora_LocallyValidatedInvoice_D_HPP
#define fatoora_LocallyValidatedInvoice_D_HPP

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
namespace capi { struct IssuanceReport; }
class IssuanceReport;
namespace capi { struct SignedInvoice; }
class SignedInvoice;
namespace capi { struct ZatcaFinding; }
class ZatcaFinding;
} // namespace fatoora




namespace fatoora {
namespace capi {
    struct LocallyValidatedInvoice;
} // namespace capi
} // namespace

namespace fatoora {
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
  inline std::unique_ptr<fatoora::SignedInvoice> invoice() const;

  /**
   * The whole evidence, to store. Its outcome is always `Passed`.
   */
  inline std::unique_ptr<fatoora::IssuanceReport> report() const;

  inline size_t warnings_len() const;

  /**
   * The warning at `index`: those of the profile report, then those about the certificate.
   */
  inline diplomat::result<std::unique_ptr<fatoora::ZatcaFinding>, std::unique_ptr<fatoora::BindingError>> warning(size_t index) const;

    inline const fatoora::capi::LocallyValidatedInvoice* AsFFI() const;
    inline fatoora::capi::LocallyValidatedInvoice* AsFFI();
    inline static const fatoora::LocallyValidatedInvoice* FromFFI(const fatoora::capi::LocallyValidatedInvoice* ptr);
    inline static fatoora::LocallyValidatedInvoice* FromFFI(fatoora::capi::LocallyValidatedInvoice* ptr);
    inline static void operator delete(void* ptr);
private:
    LocallyValidatedInvoice() = delete;
    LocallyValidatedInvoice(const fatoora::LocallyValidatedInvoice&) = delete;
    LocallyValidatedInvoice(fatoora::LocallyValidatedInvoice&&) noexcept = delete;
    LocallyValidatedInvoice operator=(const fatoora::LocallyValidatedInvoice&) = delete;
    LocallyValidatedInvoice operator=(fatoora::LocallyValidatedInvoice&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // fatoora_LocallyValidatedInvoice_D_HPP
