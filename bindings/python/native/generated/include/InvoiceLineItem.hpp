#ifndef _NATIVE_InvoiceLineItem_HPP
#define _NATIVE_InvoiceLineItem_HPP

#include "InvoiceLineItem.d.hpp"

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <memory>
#include <functional>
#include <optional>
#include <cstdlib>
#include "Adjustment.hpp"
#include "AdjustmentKind.hpp"
#include "BindingError.hpp"
#include "OriginalInvoiceRef.hpp"
#include "OtherId.hpp"
#include "TaxExemption.hpp"
#include "VatBreakdown.hpp"
#include "VatCategory.hpp"
#include "diplomat_runtime.hpp"


namespace _native {
namespace capi {
    extern "C" {

    typedef struct fatoora_InvoiceLineItem_item_gross_price_result { bool is_ok;} fatoora_InvoiceLineItem_item_gross_price_result;
    fatoora_InvoiceLineItem_item_gross_price_result fatoora_InvoiceLineItem_item_gross_price(const _native::capi::InvoiceLineItem* self, _native::diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_InvoiceLineItem_item_price_discount_result { bool is_ok;} fatoora_InvoiceLineItem_item_price_discount_result;
    fatoora_InvoiceLineItem_item_price_discount_result fatoora_InvoiceLineItem_item_price_discount(const _native::capi::InvoiceLineItem* self, _native::diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_InvoiceLineItem_item_price_base_quantity_result { bool is_ok;} fatoora_InvoiceLineItem_item_price_base_quantity_result;
    fatoora_InvoiceLineItem_item_price_base_quantity_result fatoora_InvoiceLineItem_item_price_base_quantity(const _native::capi::InvoiceLineItem* self, _native::diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_InvoiceLineItem_item_price_base_quantity_unit_code_result { bool is_ok;} fatoora_InvoiceLineItem_item_price_base_quantity_unit_code_result;
    fatoora_InvoiceLineItem_item_price_base_quantity_unit_code_result fatoora_InvoiceLineItem_item_price_base_quantity_unit_code(const _native::capi::InvoiceLineItem* self, _native::diplomat::capi::DiplomatWrite* write);

    size_t fatoora_InvoiceLineItem_adjustments_len(const _native::capi::InvoiceLineItem* self);

    typedef struct fatoora_InvoiceLineItem_adjustment_result {union {_native::capi::Adjustment* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_InvoiceLineItem_adjustment_result;
    fatoora_InvoiceLineItem_adjustment_result fatoora_InvoiceLineItem_adjustment(const _native::capi::InvoiceLineItem* self, size_t index);

    typedef struct fatoora_InvoiceLineItem_adjustment_kind_result {union {_native::capi::AdjustmentKind ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_InvoiceLineItem_adjustment_kind_result;
    fatoora_InvoiceLineItem_adjustment_kind_result fatoora_InvoiceLineItem_adjustment_kind(const _native::capi::InvoiceLineItem* self, size_t index);

    typedef struct fatoora_InvoiceLineItem_item_seller_identifier_result {union {_native::capi::OtherId* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_InvoiceLineItem_item_seller_identifier_result;
    fatoora_InvoiceLineItem_item_seller_identifier_result fatoora_InvoiceLineItem_item_seller_identifier(const _native::capi::InvoiceLineItem* self);

    typedef struct fatoora_InvoiceLineItem_item_buyer_identifier_result {union {_native::capi::OtherId* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_InvoiceLineItem_item_buyer_identifier_result;
    fatoora_InvoiceLineItem_item_buyer_identifier_result fatoora_InvoiceLineItem_item_buyer_identifier(const _native::capi::InvoiceLineItem* self);

    typedef struct fatoora_InvoiceLineItem_item_standard_identifier_result {union {_native::capi::OtherId* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_InvoiceLineItem_item_standard_identifier_result;
    fatoora_InvoiceLineItem_item_standard_identifier_result fatoora_InvoiceLineItem_item_standard_identifier(const _native::capi::InvoiceLineItem* self);

    typedef struct fatoora_InvoiceLineItem_prepayment_result {union {_native::capi::InvoiceLineItem* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_InvoiceLineItem_prepayment_result;
    fatoora_InvoiceLineItem_prepayment_result fatoora_InvoiceLineItem_prepayment(_native::diplomat::capi::DiplomatStringView description, const _native::capi::OriginalInvoiceRef* reference, const _native::capi::VatBreakdown* paid);

    typedef struct fatoora_InvoiceLineItem_with_document_reference_result {union {_native::capi::InvoiceLineItem* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_InvoiceLineItem_with_document_reference_result;
    fatoora_InvoiceLineItem_with_document_reference_result fatoora_InvoiceLineItem_with_document_reference(const _native::capi::InvoiceLineItem* self, const _native::capi::OriginalInvoiceRef* reference);

    typedef struct fatoora_InvoiceLineItem_with_tax_subtotal_result {union {_native::capi::InvoiceLineItem* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_InvoiceLineItem_with_tax_subtotal_result;
    fatoora_InvoiceLineItem_with_tax_subtotal_result fatoora_InvoiceLineItem_with_tax_subtotal(const _native::capi::InvoiceLineItem* self, const _native::capi::VatBreakdown* subtotal);

    size_t fatoora_InvoiceLineItem_document_references_len(const _native::capi::InvoiceLineItem* self);

    typedef struct fatoora_InvoiceLineItem_document_reference_result {union {_native::capi::OriginalInvoiceRef* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_InvoiceLineItem_document_reference_result;
    fatoora_InvoiceLineItem_document_reference_result fatoora_InvoiceLineItem_document_reference(const _native::capi::InvoiceLineItem* self, size_t index);

    size_t fatoora_InvoiceLineItem_tax_subtotals_len(const _native::capi::InvoiceLineItem* self);

    typedef struct fatoora_InvoiceLineItem_tax_subtotal_result {union {_native::capi::VatBreakdown* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_InvoiceLineItem_tax_subtotal_result;
    fatoora_InvoiceLineItem_tax_subtotal_result fatoora_InvoiceLineItem_tax_subtotal(const _native::capi::InvoiceLineItem* self, size_t index);

    typedef struct fatoora_InvoiceLineItem_new_result {union {_native::capi::InvoiceLineItem* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_InvoiceLineItem_new_result;
    fatoora_InvoiceLineItem_new_result fatoora_InvoiceLineItem_new(_native::diplomat::capi::DiplomatStringView description, _native::diplomat::capi::DiplomatStringView quantity, _native::diplomat::capi::DiplomatStringView unit_code, _native::diplomat::capi::DiplomatStringView unit_price, _native::diplomat::capi::DiplomatStringView rate, _native::capi::VatCategory category);

    typedef struct fatoora_InvoiceLineItem_with_metadata_result {union {_native::capi::InvoiceLineItem* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_InvoiceLineItem_with_metadata_result;
    fatoora_InvoiceLineItem_with_metadata_result fatoora_InvoiceLineItem_with_metadata(const _native::capi::InvoiceLineItem* self, _native::diplomat::capi::OptionStringView id, const _native::capi::TaxExemption* exemption);

    typedef struct fatoora_InvoiceLineItem_id_result { bool is_ok;} fatoora_InvoiceLineItem_id_result;
    fatoora_InvoiceLineItem_id_result fatoora_InvoiceLineItem_id(const _native::capi::InvoiceLineItem* self, _native::diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_InvoiceLineItem_exemption_result {union {_native::capi::TaxExemption* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_InvoiceLineItem_exemption_result;
    fatoora_InvoiceLineItem_exemption_result fatoora_InvoiceLineItem_exemption(const _native::capi::InvoiceLineItem* self);

    typedef struct fatoora_InvoiceLineItem_description_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_InvoiceLineItem_description_result;
    fatoora_InvoiceLineItem_description_result fatoora_InvoiceLineItem_description(const _native::capi::InvoiceLineItem* self, _native::diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_InvoiceLineItem_unit_code_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_InvoiceLineItem_unit_code_result;
    fatoora_InvoiceLineItem_unit_code_result fatoora_InvoiceLineItem_unit_code(const _native::capi::InvoiceLineItem* self, _native::diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_InvoiceLineItem_quantity_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_InvoiceLineItem_quantity_result;
    fatoora_InvoiceLineItem_quantity_result fatoora_InvoiceLineItem_quantity(const _native::capi::InvoiceLineItem* self, _native::diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_InvoiceLineItem_unit_price_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_InvoiceLineItem_unit_price_result;
    fatoora_InvoiceLineItem_unit_price_result fatoora_InvoiceLineItem_unit_price(const _native::capi::InvoiceLineItem* self, _native::diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_InvoiceLineItem_total_amount_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_InvoiceLineItem_total_amount_result;
    fatoora_InvoiceLineItem_total_amount_result fatoora_InvoiceLineItem_total_amount(const _native::capi::InvoiceLineItem* self, _native::diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_InvoiceLineItem_vat_rate_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_InvoiceLineItem_vat_rate_result;
    fatoora_InvoiceLineItem_vat_rate_result fatoora_InvoiceLineItem_vat_rate(const _native::capi::InvoiceLineItem* self, _native::diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_InvoiceLineItem_vat_amount_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_InvoiceLineItem_vat_amount_result;
    fatoora_InvoiceLineItem_vat_amount_result fatoora_InvoiceLineItem_vat_amount(const _native::capi::InvoiceLineItem* self, _native::diplomat::capi::DiplomatWrite* write);

    bool fatoora_InvoiceLineItem_has_vat_rate(const _native::capi::InvoiceLineItem* self);

    bool fatoora_InvoiceLineItem_has_tax_total(const _native::capi::InvoiceLineItem* self);

    bool fatoora_InvoiceLineItem_has_gross_amount(const _native::capi::InvoiceLineItem* self);

    typedef struct fatoora_InvoiceLineItem_gross_amount_result { bool is_ok;} fatoora_InvoiceLineItem_gross_amount_result;
    fatoora_InvoiceLineItem_gross_amount_result fatoora_InvoiceLineItem_gross_amount(const _native::capi::InvoiceLineItem* self, _native::diplomat::capi::DiplomatWrite* write);

    _native::capi::VatCategory fatoora_InvoiceLineItem_vat_category(const _native::capi::InvoiceLineItem* self);

    void fatoora_InvoiceLineItem_destroy(InvoiceLineItem* self);

    } // extern "C"
} // namespace capi
} // namespace

inline std::optional<std::string> _native::InvoiceLineItem::item_gross_price() const {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_InvoiceLineItem_item_gross_price(this->AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> _native::InvoiceLineItem::item_gross_price_write(W& writeable) const {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_InvoiceLineItem_item_gross_price(this->AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>(std::monostate()) : std::nullopt;
}

inline std::optional<std::string> _native::InvoiceLineItem::item_price_discount() const {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_InvoiceLineItem_item_price_discount(this->AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> _native::InvoiceLineItem::item_price_discount_write(W& writeable) const {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_InvoiceLineItem_item_price_discount(this->AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>(std::monostate()) : std::nullopt;
}

inline std::optional<std::string> _native::InvoiceLineItem::item_price_base_quantity() const {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_InvoiceLineItem_item_price_base_quantity(this->AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> _native::InvoiceLineItem::item_price_base_quantity_write(W& writeable) const {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_InvoiceLineItem_item_price_base_quantity(this->AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>(std::monostate()) : std::nullopt;
}

inline std::optional<std::string> _native::InvoiceLineItem::item_price_base_quantity_unit_code() const {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_InvoiceLineItem_item_price_base_quantity_unit_code(this->AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> _native::InvoiceLineItem::item_price_base_quantity_unit_code_write(W& writeable) const {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_InvoiceLineItem_item_price_base_quantity_unit_code(this->AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>(std::monostate()) : std::nullopt;
}

inline size_t _native::InvoiceLineItem::adjustments_len() const {
    auto result = _native::capi::fatoora_InvoiceLineItem_adjustments_len(this->AsFFI());
    return result;
}

inline _native::diplomat::result<std::unique_ptr<_native::Adjustment>, std::unique_ptr<_native::BindingError>> _native::InvoiceLineItem::adjustment(size_t index) const {
    auto result = _native::capi::fatoora_InvoiceLineItem_adjustment(this->AsFFI(),
        index);
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::Adjustment>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::Adjustment>>(std::unique_ptr<_native::Adjustment>(_native::Adjustment::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::Adjustment>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<_native::AdjustmentKind, std::unique_ptr<_native::BindingError>> _native::InvoiceLineItem::adjustment_kind(size_t index) const {
    auto result = _native::capi::fatoora_InvoiceLineItem_adjustment_kind(this->AsFFI(),
        index);
    return result.is_ok ? _native::diplomat::result<_native::AdjustmentKind, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<_native::AdjustmentKind>(_native::AdjustmentKind::FromFFI(result.ok))) : _native::diplomat::result<_native::AdjustmentKind, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<_native::diplomat::maybe_null<std::unique_ptr<_native::OtherId>>, std::unique_ptr<_native::BindingError>> _native::InvoiceLineItem::item_seller_identifier() const {
    auto result = _native::capi::fatoora_InvoiceLineItem_item_seller_identifier(this->AsFFI());
    return result.is_ok ? _native::diplomat::result<_native::diplomat::maybe_null<std::unique_ptr<_native::OtherId>>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<_native::diplomat::maybe_null<std::unique_ptr<_native::OtherId>>>(std::unique_ptr<_native::OtherId>(_native::OtherId::FromFFI(result.ok)))) : _native::diplomat::result<_native::diplomat::maybe_null<std::unique_ptr<_native::OtherId>>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<_native::diplomat::maybe_null<std::unique_ptr<_native::OtherId>>, std::unique_ptr<_native::BindingError>> _native::InvoiceLineItem::item_buyer_identifier() const {
    auto result = _native::capi::fatoora_InvoiceLineItem_item_buyer_identifier(this->AsFFI());
    return result.is_ok ? _native::diplomat::result<_native::diplomat::maybe_null<std::unique_ptr<_native::OtherId>>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<_native::diplomat::maybe_null<std::unique_ptr<_native::OtherId>>>(std::unique_ptr<_native::OtherId>(_native::OtherId::FromFFI(result.ok)))) : _native::diplomat::result<_native::diplomat::maybe_null<std::unique_ptr<_native::OtherId>>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<_native::diplomat::maybe_null<std::unique_ptr<_native::OtherId>>, std::unique_ptr<_native::BindingError>> _native::InvoiceLineItem::item_standard_identifier() const {
    auto result = _native::capi::fatoora_InvoiceLineItem_item_standard_identifier(this->AsFFI());
    return result.is_ok ? _native::diplomat::result<_native::diplomat::maybe_null<std::unique_ptr<_native::OtherId>>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<_native::diplomat::maybe_null<std::unique_ptr<_native::OtherId>>>(std::unique_ptr<_native::OtherId>(_native::OtherId::FromFFI(result.ok)))) : _native::diplomat::result<_native::diplomat::maybe_null<std::unique_ptr<_native::OtherId>>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::unique_ptr<_native::InvoiceLineItem>, std::unique_ptr<_native::BindingError>> _native::InvoiceLineItem::prepayment(std::string_view description, const _native::OriginalInvoiceRef& reference, const _native::VatBreakdown& paid) {
    auto result = _native::capi::fatoora_InvoiceLineItem_prepayment({description.data(), description.size()},
        reference.AsFFI(),
        paid.AsFFI());
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::InvoiceLineItem>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::InvoiceLineItem>>(std::unique_ptr<_native::InvoiceLineItem>(_native::InvoiceLineItem::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::InvoiceLineItem>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::unique_ptr<_native::InvoiceLineItem>, std::unique_ptr<_native::BindingError>> _native::InvoiceLineItem::with_document_reference(const _native::OriginalInvoiceRef& reference) const {
    auto result = _native::capi::fatoora_InvoiceLineItem_with_document_reference(this->AsFFI(),
        reference.AsFFI());
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::InvoiceLineItem>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::InvoiceLineItem>>(std::unique_ptr<_native::InvoiceLineItem>(_native::InvoiceLineItem::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::InvoiceLineItem>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::unique_ptr<_native::InvoiceLineItem>, std::unique_ptr<_native::BindingError>> _native::InvoiceLineItem::with_tax_subtotal(const _native::VatBreakdown& subtotal) const {
    auto result = _native::capi::fatoora_InvoiceLineItem_with_tax_subtotal(this->AsFFI(),
        subtotal.AsFFI());
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::InvoiceLineItem>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::InvoiceLineItem>>(std::unique_ptr<_native::InvoiceLineItem>(_native::InvoiceLineItem::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::InvoiceLineItem>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline size_t _native::InvoiceLineItem::document_references_len() const {
    auto result = _native::capi::fatoora_InvoiceLineItem_document_references_len(this->AsFFI());
    return result;
}

inline _native::diplomat::result<std::unique_ptr<_native::OriginalInvoiceRef>, std::unique_ptr<_native::BindingError>> _native::InvoiceLineItem::document_reference(size_t index) const {
    auto result = _native::capi::fatoora_InvoiceLineItem_document_reference(this->AsFFI(),
        index);
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::OriginalInvoiceRef>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::OriginalInvoiceRef>>(std::unique_ptr<_native::OriginalInvoiceRef>(_native::OriginalInvoiceRef::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::OriginalInvoiceRef>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline size_t _native::InvoiceLineItem::tax_subtotals_len() const {
    auto result = _native::capi::fatoora_InvoiceLineItem_tax_subtotals_len(this->AsFFI());
    return result;
}

inline _native::diplomat::result<std::unique_ptr<_native::VatBreakdown>, std::unique_ptr<_native::BindingError>> _native::InvoiceLineItem::tax_subtotal(size_t index) const {
    auto result = _native::capi::fatoora_InvoiceLineItem_tax_subtotal(this->AsFFI(),
        index);
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::VatBreakdown>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::VatBreakdown>>(std::unique_ptr<_native::VatBreakdown>(_native::VatBreakdown::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::VatBreakdown>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::unique_ptr<_native::InvoiceLineItem>, std::unique_ptr<_native::BindingError>> _native::InvoiceLineItem::new_(std::string_view description, std::string_view quantity, std::string_view unit_code, std::string_view unit_price, std::string_view rate, _native::VatCategory category) {
    auto result = _native::capi::fatoora_InvoiceLineItem_new({description.data(), description.size()},
        {quantity.data(), quantity.size()},
        {unit_code.data(), unit_code.size()},
        {unit_price.data(), unit_price.size()},
        {rate.data(), rate.size()},
        category.AsFFI());
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::InvoiceLineItem>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::InvoiceLineItem>>(std::unique_ptr<_native::InvoiceLineItem>(_native::InvoiceLineItem::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::InvoiceLineItem>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::unique_ptr<_native::InvoiceLineItem>, std::unique_ptr<_native::BindingError>> _native::InvoiceLineItem::with_metadata(std::optional<std::string_view> id, const _native::TaxExemption& exemption) const {
    auto result = _native::capi::fatoora_InvoiceLineItem_with_metadata(this->AsFFI(),
        id.has_value() ? (_native::diplomat::capi::OptionStringView{ { {id.value().data(), id.value().size()} }, true }) : (_native::diplomat::capi::OptionStringView{ {}, false }),
        exemption.AsFFI());
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::InvoiceLineItem>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::InvoiceLineItem>>(std::unique_ptr<_native::InvoiceLineItem>(_native::InvoiceLineItem::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::InvoiceLineItem>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline std::optional<std::string> _native::InvoiceLineItem::id() const {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_InvoiceLineItem_id(this->AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> _native::InvoiceLineItem::id_write(W& writeable) const {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_InvoiceLineItem_id(this->AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>(std::monostate()) : std::nullopt;
}

inline _native::diplomat::result<std::unique_ptr<_native::TaxExemption>, std::unique_ptr<_native::BindingError>> _native::InvoiceLineItem::exemption() const {
    auto result = _native::capi::fatoora_InvoiceLineItem_exemption(this->AsFFI());
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::TaxExemption>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::TaxExemption>>(std::unique_ptr<_native::TaxExemption>(_native::TaxExemption::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::TaxExemption>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> _native::InvoiceLineItem::description() const {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_InvoiceLineItem_description(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::string>(std::move(output))) : _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}
template<typename W>
inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::InvoiceLineItem::description_write(W& writeable) const {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_InvoiceLineItem_description(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> _native::InvoiceLineItem::unit_code() const {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_InvoiceLineItem_unit_code(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::string>(std::move(output))) : _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}
template<typename W>
inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::InvoiceLineItem::unit_code_write(W& writeable) const {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_InvoiceLineItem_unit_code(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> _native::InvoiceLineItem::quantity() const {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_InvoiceLineItem_quantity(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::string>(std::move(output))) : _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}
template<typename W>
inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::InvoiceLineItem::quantity_write(W& writeable) const {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_InvoiceLineItem_quantity(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> _native::InvoiceLineItem::unit_price() const {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_InvoiceLineItem_unit_price(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::string>(std::move(output))) : _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}
template<typename W>
inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::InvoiceLineItem::unit_price_write(W& writeable) const {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_InvoiceLineItem_unit_price(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> _native::InvoiceLineItem::total_amount() const {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_InvoiceLineItem_total_amount(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::string>(std::move(output))) : _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}
template<typename W>
inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::InvoiceLineItem::total_amount_write(W& writeable) const {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_InvoiceLineItem_total_amount(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> _native::InvoiceLineItem::vat_rate() const {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_InvoiceLineItem_vat_rate(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::string>(std::move(output))) : _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}
template<typename W>
inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::InvoiceLineItem::vat_rate_write(W& writeable) const {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_InvoiceLineItem_vat_rate(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> _native::InvoiceLineItem::vat_amount() const {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_InvoiceLineItem_vat_amount(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::string>(std::move(output))) : _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}
template<typename W>
inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::InvoiceLineItem::vat_amount_write(W& writeable) const {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_InvoiceLineItem_vat_amount(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline bool _native::InvoiceLineItem::has_vat_rate() const {
    auto result = _native::capi::fatoora_InvoiceLineItem_has_vat_rate(this->AsFFI());
    return result;
}

inline bool _native::InvoiceLineItem::has_tax_total() const {
    auto result = _native::capi::fatoora_InvoiceLineItem_has_tax_total(this->AsFFI());
    return result;
}

inline bool _native::InvoiceLineItem::has_gross_amount() const {
    auto result = _native::capi::fatoora_InvoiceLineItem_has_gross_amount(this->AsFFI());
    return result;
}

inline std::optional<std::string> _native::InvoiceLineItem::gross_amount() const {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_InvoiceLineItem_gross_amount(this->AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> _native::InvoiceLineItem::gross_amount_write(W& writeable) const {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_InvoiceLineItem_gross_amount(this->AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>(std::monostate()) : std::nullopt;
}

inline _native::VatCategory _native::InvoiceLineItem::vat_category() const {
    auto result = _native::capi::fatoora_InvoiceLineItem_vat_category(this->AsFFI());
    return _native::VatCategory::FromFFI(result);
}

inline const _native::capi::InvoiceLineItem* _native::InvoiceLineItem::AsFFI() const {
    return reinterpret_cast<const _native::capi::InvoiceLineItem*>(this);
}

inline _native::capi::InvoiceLineItem* _native::InvoiceLineItem::AsFFI() {
    return reinterpret_cast<_native::capi::InvoiceLineItem*>(this);
}

inline const _native::InvoiceLineItem* _native::InvoiceLineItem::FromFFI(const _native::capi::InvoiceLineItem* ptr) {
    return reinterpret_cast<const _native::InvoiceLineItem*>(ptr);
}

inline _native::InvoiceLineItem* _native::InvoiceLineItem::FromFFI(_native::capi::InvoiceLineItem* ptr) {
    return reinterpret_cast<_native::InvoiceLineItem*>(ptr);
}

inline void _native::InvoiceLineItem::operator delete(void* ptr) {
    _native::capi::fatoora_InvoiceLineItem_destroy(reinterpret_cast<_native::capi::InvoiceLineItem*>(ptr));
}


#endif // _NATIVE_InvoiceLineItem_HPP
