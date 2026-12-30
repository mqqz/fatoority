#ifndef _NATIVE_InvoiceData_D_HPP
#define _NATIVE_InvoiceData_D_HPP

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
namespace capi { struct AllowanceCharge; }
class AllowanceCharge;
namespace capi { struct BindingError; }
class BindingError;
namespace capi { struct InvoiceLineItem; }
class InvoiceLineItem;
namespace capi { struct InvoiceNote; }
class InvoiceNote;
namespace capi { struct OriginalInvoiceRef; }
class OriginalInvoiceRef;
namespace capi { struct Party; }
class Party;
namespace capi { struct PaymentMeans; }
class PaymentMeans;
class InvoiceSubType;
class InvoiceTypeKind;
class VatCategory;
} // namespace _native



namespace _native {
namespace capi {
    struct InvoiceData;
} // namespace capi
} // namespace

namespace _native {
class InvoiceData {
public:

  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> issue_time() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> issue_time_write(W& writeable_output) const;

  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> issue_date() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> issue_date_write(W& writeable_output) const;

  inline size_t payment_means_len() const;

  inline _native::diplomat::result<std::unique_ptr<_native::PaymentMeans>, std::unique_ptr<_native::BindingError>> payment_means(size_t index) const;

  inline std::optional<std::string> purchase_order_id() const;
  template<typename W>
  inline std::optional<std::monostate> purchase_order_id_write(W& writeable_output) const;

  inline std::optional<std::string> contract_id() const;
  template<typename W>
  inline std::optional<std::monostate> contract_id_write(W& writeable_output) const;

  inline std::optional<std::string> payment_instruction() const;
  template<typename W>
  inline std::optional<std::monostate> payment_instruction_write(W& writeable_output) const;

  inline std::optional<std::string> actual_delivery_date() const;
  template<typename W>
  inline std::optional<std::monostate> actual_delivery_date_write(W& writeable_output) const;

  inline std::optional<std::string> latest_delivery_date() const;
  template<typename W>
  inline std::optional<std::monostate> latest_delivery_date_write(W& writeable_output) const;

  inline std::optional<std::string> tax_currency() const;
  template<typename W>
  inline std::optional<std::monostate> tax_currency_write(W& writeable_output) const;

  inline std::optional<std::string> tax_currency_amount() const;
  template<typename W>
  inline std::optional<std::monostate> tax_currency_amount_write(W& writeable_output) const;

  inline size_t adjustments_len() const;

  inline _native::diplomat::result<std::unique_ptr<_native::AllowanceCharge>, std::unique_ptr<_native::BindingError>> adjustment(size_t index) const;

  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> id() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> id_write(W& writeable_output) const;

  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> uuid() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> uuid_write(W& writeable_output) const;

  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> previous_invoice_hash() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> previous_invoice_hash_write(W& writeable_output) const;

  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> payment_means_code() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> payment_means_code_write(W& writeable_output) const;

  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> currency() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> currency_write(W& writeable_output) const;

  /**
   * The issue time on the clock that the invoice states, as RFC 3339 text:
   * `2026-03-01T00:30:00+03:00` for Riyadh time, or with a final `Z` for UTC. The builder
   * takes this text, so a new invoice can state the same date and time. An imported time of
   * 24:00:00 reads as 00:00:00 on the next day.
   */
  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> issue_datetime() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> issue_datetime_write(W& writeable_output) const;

  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> invoice_level_charge() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> invoice_level_charge_write(W& writeable_output) const;

  inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> invoice_level_discount() const;
  template<typename W>
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> invoice_level_discount_write(W& writeable_output) const;

  inline std::optional<std::string> allowance_reason() const;
  template<typename W>
  inline std::optional<std::monostate> allowance_reason_write(W& writeable_output) const;

  inline uint64_t invoice_counter() const;

  /**
   * Get the VAT category of the first line. The VAT breakdown of the totals has all of them.
   */
  inline _native::VatCategory vat_category() const;

  inline uint8_t flags() const;

  inline _native::InvoiceTypeKind invoice_type_kind() const;

  inline _native::InvoiceSubType invoice_sub_type() const;

  inline _native::diplomat::result<std::unique_ptr<_native::Party>, std::unique_ptr<_native::BindingError>> seller() const;

  inline _native::diplomat::result<_native::diplomat::maybe_null<std::unique_ptr<_native::Party>>, std::unique_ptr<_native::BindingError>> buyer() const;

  inline _native::diplomat::result<_native::diplomat::maybe_null<std::unique_ptr<_native::InvoiceNote>>, std::unique_ptr<_native::BindingError>> note() const;

  inline size_t line_items_len() const;

  inline _native::diplomat::result<std::unique_ptr<_native::InvoiceLineItem>, std::unique_ptr<_native::BindingError>> line_item(size_t index) const;

  inline _native::diplomat::result<_native::diplomat::maybe_null<std::unique_ptr<_native::OriginalInvoiceRef>>, std::unique_ptr<_native::BindingError>> original_invoice_ref() const;

  inline std::optional<std::string> original_invoice_reason() const;
  template<typename W>
  inline std::optional<std::monostate> original_invoice_reason_write(W& writeable_output) const;

  inline size_t notes_len() const;

  inline _native::diplomat::result<std::unique_ptr<_native::InvoiceNote>, std::unique_ptr<_native::BindingError>> note_at(size_t index) const;

  inline size_t billing_references_len() const;

  inline _native::diplomat::result<std::unique_ptr<_native::OriginalInvoiceRef>, std::unique_ptr<_native::BindingError>> billing_reference(size_t index) const;

    inline const _native::capi::InvoiceData* AsFFI() const;
    inline _native::capi::InvoiceData* AsFFI();
    inline static const _native::InvoiceData* FromFFI(const _native::capi::InvoiceData* ptr);
    inline static _native::InvoiceData* FromFFI(_native::capi::InvoiceData* ptr);
    inline static void operator delete(void* ptr);
private:
    InvoiceData() = delete;
    InvoiceData(const _native::InvoiceData&) = delete;
    InvoiceData(_native::InvoiceData&&) noexcept = delete;
    InvoiceData operator=(const _native::InvoiceData&) = delete;
    InvoiceData operator=(_native::InvoiceData&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // _NATIVE_InvoiceData_D_HPP
