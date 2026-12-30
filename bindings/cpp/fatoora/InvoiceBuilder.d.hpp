#ifndef fatoora_InvoiceBuilder_D_HPP
#define fatoora_InvoiceBuilder_D_HPP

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
} // namespace fatoora




namespace fatoora {
namespace capi {
    struct InvoiceBuilder;
} // namespace capi
} // namespace

namespace fatoora {
class InvoiceBuilder {
public:

  /**
   * Add another identifier to the seller that is set.
   *
   * It belongs to that seller: setting the seller again replaces it too.
   * Fails if no seller is set yet.
   */
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> add_seller_identifier(std::string_view value, std::optional<std::string_view> scheme);

  /**
   * Add another identifier to the buyer that is set.
   *
   * It belongs to that buyer: setting the buyer again replaces it too.
   * Fails if no buyer is set yet.
   */
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> add_buyer_identifier(std::string_view value, std::optional<std::string_view> scheme);

  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> add_vat_breakdown(const fatoora::VatBreakdown& value);

  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> add_payment_means(const fatoora::PaymentMeans& value);

  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> add_note(std::optional<std::string_view> language, std::string_view value);

  /**
   * Append a document-level allowance (discount), mirroring core `InvoiceBuilder::allowance`.
   */
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> add_allowance(const fatoora::Adjustment& value, fatoora::VatCategory category, std::string_view rate, const fatoora::TaxExemption& exemption);

  /**
   * Append a document-level charge, mirroring core `InvoiceBuilder::charge`.
   */
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> add_charge(const fatoora::Adjustment& value, fatoora::VatCategory category, std::string_view rate, const fatoora::TaxExemption& exemption);

  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> set_buyer_without_address(std::string_view name, std::optional<std::string_view> vat_id, std::optional<std::string_view> other_id, std::optional<std::string_view> scheme);

  /**
   * Construct a credit or debit note with a complete billing reference.
   */
  inline static diplomat::result<std::unique_ptr<fatoora::InvoiceBuilder>, std::unique_ptr<fatoora::BindingError>> new_with_reference(fatoora::InvoiceTypeKind kind, fatoora::InvoiceSubType subtype, const fatoora::OriginalInvoiceRef& reference, std::string_view reason);

  /**
   * Sets the reason for a credit or debit note: the first note of every payment means,
   * as ZATCA wants a note on each one (BR-KSA-17). In other invoices it only goes on the
   * first payment means. The payment means can be added before or after this call, and
   * their own notes follow. If a payment means already starts with the same text, it is
   * not repeated there. Replaces the note of an earlier call and the reason given to the
   * constructor, but no note of a payment means.
   */
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> set_payment_instruction(std::string_view instruction);

  /**
   * Sets the prepaid amount, which reduces the amount to pay. Not needed with prepayment
   * lines: building adds up what they state. An amount that is set, also zero, must be
   * equal to that sum.
   */
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> set_prepaid_amount(std::string_view amount);

  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> set_payable_rounding_amount(std::string_view amount);

  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> set_delivery(std::optional<std::string_view> actual, std::optional<std::string_view> latest);

  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> set_tax_currency(std::string_view currency, std::string_view amount);

  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> add_tax_exemption(fatoora::VatCategory category, std::string_view rate, const fatoora::TaxExemption& exemption);

  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> add_adjustment(const fatoora::AllowanceCharge& adjustment);

  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> add_item(const fatoora::InvoiceLineItem& item);

  inline static diplomat::result<std::unique_ptr<fatoora::InvoiceBuilder>, std::unique_ptr<fatoora::BindingError>> new_(fatoora::InvoiceTypeKind kind, fatoora::InvoiceSubType subtype, std::optional<std::string_view> original_id, std::optional<std::string_view> original_uuid, std::optional<std::string_view> original_date, std::optional<std::string_view> reason);

  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> add_billing_reference(const fatoora::OriginalInvoiceRef& value);

  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> set_purchase_order_id(std::string_view value);

  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> set_contract_id(std::string_view value);

  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> set_id(std::string_view value);

  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> set_uuid(std::string_view value);

  /**
   * Sets the issue time: `YYYY-MM-DDTHH:MM:SS` in Riyadh time, or with a final `Z` in
   * UTC. The invoice states the same clock. Between 00:00 and 03:00 in Riyadh, the UTC
   * date is the day before, which can be in another tax period. Riyadh time can also end
   * with `+03:00`; another offset is an error.
   */
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> set_issue_datetime(std::string_view value);

  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> set_currency(std::string_view value);

  /**
   * Sets the hash of the invoice issued before this one, in Base64. It is not a checksum
   * of the previous XML file, and the builder does not check it.
   */
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> set_previous_invoice_hash(std::string_view value);

  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> set_invoice_counter(uint64_t value);

  /**
   * Set the invoice counter and the previous invoice hash together.
   *
   * Building fails if either was also set on its own to another value.
   */
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> set_chain_position(const fatoora::ChainPosition& value);

  /**
   * Does nothing: every line has its own VAT category.
   */
  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> set_vat_category(fatoora::VatCategory value);

  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> set_flags(uint8_t value);

  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> set_seller(std::string_view name, const fatoora::Address& address, std::string_view vat_id, std::optional<std::string_view> other_id, std::optional<std::string_view> scheme);

  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> set_buyer(std::string_view name, const fatoora::Address& address, std::optional<std::string_view> vat_id, std::optional<std::string_view> other_id, std::optional<std::string_view> scheme);

  inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> add_line_item(std::string_view description, std::string_view quantity, std::string_view unit_code, std::string_view unit_price, std::string_view vat_rate, fatoora::VatCategory category);

  inline diplomat::result<std::unique_ptr<fatoora::FinalizedInvoice>, std::unique_ptr<fatoora::BindingError>> build();

    inline const fatoora::capi::InvoiceBuilder* AsFFI() const;
    inline fatoora::capi::InvoiceBuilder* AsFFI();
    inline static const fatoora::InvoiceBuilder* FromFFI(const fatoora::capi::InvoiceBuilder* ptr);
    inline static fatoora::InvoiceBuilder* FromFFI(fatoora::capi::InvoiceBuilder* ptr);
    inline static void operator delete(void* ptr);
private:
    InvoiceBuilder() = delete;
    InvoiceBuilder(const fatoora::InvoiceBuilder&) = delete;
    InvoiceBuilder(fatoora::InvoiceBuilder&&) noexcept = delete;
    InvoiceBuilder operator=(const fatoora::InvoiceBuilder&) = delete;
    InvoiceBuilder operator=(fatoora::InvoiceBuilder&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // fatoora_InvoiceBuilder_D_HPP
