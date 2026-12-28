#ifndef _NATIVE_InvoiceBuilder_D_HPP
#define _NATIVE_InvoiceBuilder_D_HPP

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
namespace capi { struct Address; }
class Address;
namespace capi { struct Adjustment; }
class Adjustment;
namespace capi { struct AllowanceCharge; }
class AllowanceCharge;
namespace capi { struct BindingError; }
class BindingError;
namespace capi { struct ChainPosition; }
class ChainPosition;
namespace capi { struct FinalizedInvoice; }
class FinalizedInvoice;
namespace capi { struct InvoiceBuilder; }
class InvoiceBuilder;
namespace capi { struct InvoiceLineItem; }
class InvoiceLineItem;
namespace capi { struct OriginalInvoiceRef; }
class OriginalInvoiceRef;
namespace capi { struct PaymentMeans; }
class PaymentMeans;
namespace capi { struct TaxExemption; }
class TaxExemption;
namespace capi { struct VatBreakdown; }
class VatBreakdown;
class InvoiceSubType;
class InvoiceTypeKind;
class VatCategory;
} // namespace _native



namespace _native {
namespace capi {
    struct InvoiceBuilder;
} // namespace capi
} // namespace

namespace _native {
class InvoiceBuilder {
public:

  /**
   * Add another identifier to the seller that is set.
   *
   * It belongs to that seller: setting the seller again replaces it too.
   * Fails if no seller is set yet.
   */
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> add_seller_identifier(std::string_view value, std::optional<std::string_view> scheme);

  /**
   * Add another identifier to the buyer that is set.
   *
   * It belongs to that buyer: setting the buyer again replaces it too.
   * Fails if no buyer is set yet.
   */
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> add_buyer_identifier(std::string_view value, std::optional<std::string_view> scheme);

  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> add_vat_breakdown(const _native::VatBreakdown& value);

  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> add_payment_means(const _native::PaymentMeans& value);

  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> add_note(std::optional<std::string_view> language, std::string_view value);

  /**
   * Append a document-level allowance (discount), mirroring core `InvoiceBuilder::allowance`.
   */
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> add_allowance(const _native::Adjustment& value, _native::VatCategory category, std::string_view rate, const _native::TaxExemption& exemption);

  /**
   * Append a document-level charge, mirroring core `InvoiceBuilder::charge`.
   */
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> add_charge(const _native::Adjustment& value, _native::VatCategory category, std::string_view rate, const _native::TaxExemption& exemption);

  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> set_buyer_without_address(std::string_view name, std::optional<std::string_view> vat_id, std::optional<std::string_view> other_id, std::optional<std::string_view> scheme);

  /**
   * Construct a credit or debit note with a complete billing reference.
   */
  inline static _native::diplomat::result<std::unique_ptr<_native::InvoiceBuilder>, std::unique_ptr<_native::BindingError>> new_with_reference(_native::InvoiceTypeKind kind, _native::InvoiceSubType subtype, const _native::OriginalInvoiceRef& reference, std::string_view reason);

  /**
   * Sets the reason for a credit or debit note: the first note of every payment means,
   * as ZATCA wants a note on each one (BR-KSA-17). In other invoices it only goes on the
   * first payment means. The payment means can be added before or after this call, and
   * their own notes follow. If a payment means already starts with the same text, it is
   * not repeated there. Replaces the note of an earlier call and the reason given to the
   * constructor, but no note of a payment means.
   */
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> set_payment_instruction(std::string_view instruction);

  /**
   * Sets the prepaid amount, which reduces the amount to pay. Not needed with prepayment
   * lines: building adds up what they state. An amount that is set, also zero, must be
   * equal to that sum.
   */
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> set_prepaid_amount(std::string_view amount);

  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> set_payable_rounding_amount(std::string_view amount);

  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> set_delivery(std::optional<std::string_view> actual, std::optional<std::string_view> latest);

  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> set_tax_currency(std::string_view currency, std::string_view amount);

  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> add_tax_exemption(_native::VatCategory category, std::string_view rate, const _native::TaxExemption& exemption);

  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> add_adjustment(const _native::AllowanceCharge& adjustment);

  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> add_item(const _native::InvoiceLineItem& item);

  inline static _native::diplomat::result<std::unique_ptr<_native::InvoiceBuilder>, std::unique_ptr<_native::BindingError>> new_(_native::InvoiceTypeKind kind, _native::InvoiceSubType subtype, std::optional<std::string_view> original_id, std::optional<std::string_view> original_uuid, std::optional<std::string_view> original_date, std::optional<std::string_view> reason);

  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> add_billing_reference(const _native::OriginalInvoiceRef& value);

  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> set_purchase_order_id(std::string_view value);

  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> set_contract_id(std::string_view value);

  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> set_id(std::string_view value);

  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> set_uuid(std::string_view value);

  /**
   * Sets the issue time: `YYYY-MM-DDTHH:MM:SS` in Riyadh time, or with a final `Z` in
   * UTC. The invoice states the same clock. Between 00:00 and 03:00 in Riyadh, the UTC
   * date is the day before, which can be in another tax period. Riyadh time can also end
   * with `+03:00`; another offset is an error.
   */
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> set_issue_datetime(std::string_view value);

  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> set_currency(std::string_view value);

  /**
   * Sets the hash of the invoice issued before this one, in Base64. It is not a checksum
   * of the previous XML file, and the builder does not check it.
   */
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> set_previous_invoice_hash(std::string_view value);

  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> set_invoice_counter(uint64_t value);

  /**
   * Set the invoice counter and the previous invoice hash together.
   *
   * Building fails if either was also set on its own to another value.
   */
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> set_chain_position(const _native::ChainPosition& value);

  /**
   * Does nothing: every line has its own VAT category.
   */
  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> set_vat_category(_native::VatCategory value);

  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> set_flags(uint8_t value);

  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> set_seller(std::string_view name, const _native::Address& address, std::string_view vat_id, std::optional<std::string_view> other_id, std::optional<std::string_view> scheme);

  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> set_buyer(std::string_view name, const _native::Address& address, std::optional<std::string_view> vat_id, std::optional<std::string_view> other_id, std::optional<std::string_view> scheme);

  inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> add_line_item(std::string_view description, std::string_view quantity, std::string_view unit_code, std::string_view unit_price, std::string_view vat_rate, _native::VatCategory category);

  inline _native::diplomat::result<std::unique_ptr<_native::FinalizedInvoice>, std::unique_ptr<_native::BindingError>> build();

    inline const _native::capi::InvoiceBuilder* AsFFI() const;
    inline _native::capi::InvoiceBuilder* AsFFI();
    inline static const _native::InvoiceBuilder* FromFFI(const _native::capi::InvoiceBuilder* ptr);
    inline static _native::InvoiceBuilder* FromFFI(_native::capi::InvoiceBuilder* ptr);
    inline static void operator delete(void* ptr);
private:
    InvoiceBuilder() = delete;
    InvoiceBuilder(const _native::InvoiceBuilder&) = delete;
    InvoiceBuilder(_native::InvoiceBuilder&&) noexcept = delete;
    InvoiceBuilder operator=(const _native::InvoiceBuilder&) = delete;
    InvoiceBuilder operator=(_native::InvoiceBuilder&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // _NATIVE_InvoiceBuilder_D_HPP
