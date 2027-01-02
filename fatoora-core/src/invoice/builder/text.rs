//! What [`InvoiceBuilder::build`] requires of the texts of an invoice.
//!
//! The patterns here name every field and have no `..`, so a new field does not compile until it
//! has a rule.
use super::{InvoiceBuilder, PendingAdjustment};
use crate::invoice::{
    Address, Adjustment, AllowanceCharge, InvoiceField, InvoiceNote, LineItem, OriginalInvoiceRef,
    OtherId, Party, PartyRole, PaymentAccount, PaymentMeans, TaxExemption, ValidationIssue,
    ValidationKind,
};

/// Whether XML 1.0 can have the character. It cannot have the others as a reference either.
fn allowed_in_xml(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r' | ' '..='\u{fffd}' | '\u{10000}'..)
}

/// Collects the issues of the texts, of one line or of the invoice itself.
struct Texts<'a> {
    issues: &'a mut Vec<ValidationIssue>,
    line: Option<usize>,
}

impl InvoiceBuilder {
    /// Reports every text that could not be read again, and trims those that reading trims:
    /// identifiers, their schemes, unit codes and payment means codes.
    pub(super) fn check_texts(&mut self, issues: &mut Vec<ValidationIssue>) {
        let Self {
            id,
            uuid,
            previous_invoice_hash,
            notes,
            billing_references,
            purchase_order_id,
            contract_id,
            seller,
            buyer,
            line_items,
            payment_means,
            payment_instruction,
            adjustments,
            exemptions,
            supplied_breakdowns,
            // No free text: checked types and numbers.
            invoice_type: _,
            issue_datetime: _,
            currency: _,
            tax_currency: _,
            tax_currency_amount: _,
            invoice_counter: _,
            chain_position: _,
            delivery: _,
            prepaid_amount: _,
            imported: _,
            payable_rounding_amount: _,
            flags: _,
            identifier_without_party: _,
        } = self;
        let mut texts = Texts { issues, line: None };
        for reference in billing_references {
            texts.reference(InvoiceField::OriginalInvoiceId, reference);
        }
        for (field, id) in [
            (InvoiceField::Id, id),
            (InvoiceField::PurchaseOrderId, purchase_order_id),
            (InvoiceField::ContractId, contract_id),
        ] {
            if let Some(id) = id {
                texts.id(field, id);
            }
        }
        if let Some(uuid) = uuid {
            texts.id(InvoiceField::Uuid, &mut uuid.0);
        }
        if let Some(hash) = previous_invoice_hash {
            texts.id(InvoiceField::PreviousInvoiceHash, &mut hash.0);
        }
        if let Some(seller) = seller {
            // The QR code needs the name.
            texts.name(InvoiceField::Seller, &seller.name);
            texts.party(InvoiceField::Seller, InvoiceField::SellerIdentifier, seller);
        }
        if let Some(buyer) = buyer {
            texts.party(InvoiceField::Buyer, InvoiceField::BuyerIdentifier, buyer);
        }
        for InvoiceNote {
            language,
            text,
            language_omitted: _,
        } in notes
        {
            texts.free(InvoiceField::Note, language);
            texts.free(InvoiceField::Note, text);
        }
        for payment in payment_means {
            texts.payment(payment);
        }
        texts.optional(InvoiceField::PaymentInstruction, payment_instruction);
        for entry in adjustments {
            match entry {
                PendingAdjustment::Requested(kind, request) => {
                    texts.adjustment(kind.document_field(), request.adjustment());
                    texts.exemption(request.exemption());
                }
                PendingAdjustment::Supplied(AllowanceCharge {
                    reason,
                    reason_code,
                    exemption,
                    kind,
                    omitted_rate: _,
                    base_amount: _,
                    percentage: _,
                    tax_category_count: _,
                    amount: _,
                    category: _,
                    rate: _,
                }) => {
                    texts.optional(kind.document_field(), reason);
                    texts.optional(kind.document_field(), reason_code);
                    texts.exemption(exemption);
                }
            }
        }
        for (_, _, exemption) in exemptions {
            texts.exemption(exemption);
        }
        for breakdown in supplied_breakdowns {
            texts.exemption(&breakdown.exemption);
        }
        for (index, line) in line_items.iter_mut().enumerate() {
            texts.line = Some(index);
            texts.line_item(line);
        }
    }
}

impl Texts<'_> {
    fn push(&mut self, field: InvoiceField, kind: ValidationKind) {
        let issue = ValidationIssue::new(field, kind, self.line);
        // One field name can stand for several texts, such as the parts of an address.
        if self.issues.last() != Some(&issue) {
            self.issues.push(issue);
        }
    }

    /// Text that can be blank: ZATCA's rules decide about it.
    fn free(&mut self, field: InvoiceField, value: &str) {
        if !value.chars().all(allowed_in_xml) {
            self.push(field, ValidationKind::InvalidFormat);
        }
    }

    fn optional(&mut self, field: InvoiceField, value: &Option<String>) {
        if let Some(value) = value {
            self.free(field, value);
        }
    }

    /// Text that cannot be blank, and keeps the spaces around it.
    fn name(&mut self, field: InvoiceField, value: &str) {
        if value.trim().is_empty() {
            self.push(field, ValidationKind::Empty);
        }
        self.free(field, value);
    }

    /// Text that reading trims, such as an identifier: not blank, and without spaces around it.
    fn id(&mut self, field: InvoiceField, value: &mut String) {
        let trimmed = value.trim();
        if trimmed.len() != value.len() {
            *value = trimmed.to_owned();
        }
        self.name(field, value);
    }

    fn other_id(&mut self, field: InvoiceField, id: &mut OtherId) {
        let OtherId { value, scheme_id } = id;
        self.id(field, value);
        if let Some(scheme) = scheme_id {
            self.id(field, scheme);
        }
    }

    fn party<R: PartyRole>(
        &mut self,
        field: InvoiceField,
        id_field: InvoiceField,
        party: &mut Party<R>,
    ) {
        let Party {
            _marker,
            name,
            address,
            vat_id,
            identifiers,
        } = party;
        self.free(field, name);
        if let Some(vat_id) = vat_id {
            self.id(field, &mut vat_id.0);
        }
        if let Some(address) = address {
            let Address {
                province,
                country_code: _,
                city,
                street,
                additional_street,
                building_number,
                additional_number,
                postal_code,
                district,
            } = address;
            for part in [city, street, building_number, postal_code] {
                self.free(field, part);
            }
            for part in [province, additional_street, additional_number, district] {
                self.optional(field, part);
            }
        }
        for id in identifiers {
            self.other_id(id_field, id);
        }
    }

    fn reference(&mut self, field: InvoiceField, reference: &mut OriginalInvoiceRef) {
        let OriginalInvoiceRef {
            id,
            uuid,
            issue_date: _,
            issue_time: _,
            document_type_code,
        } = reference;
        self.id(field, id);
        if let Some(uuid) = uuid {
            self.id(field, &mut uuid.0);
        }
        self.optional(field, document_type_code);
    }

    fn exemption(&mut self, exemption: &TaxExemption) {
        let TaxExemption {
            reason_code,
            reason,
        } = exemption;
        self.optional(InvoiceField::TaxExemption, reason_code);
        self.optional(InvoiceField::TaxExemption, reason);
    }

    fn adjustment(&mut self, field: InvoiceField, adjustment: &Adjustment) {
        let Adjustment {
            amount: _,
            base_amount: _,
            percentage: _,
            reason,
            reason_code,
        } = adjustment;
        self.optional(field, reason);
        self.optional(field, reason_code);
    }

    fn payment(&mut self, payment: &mut PaymentMeans) {
        let PaymentMeans {
            payment_means_type_code,
            instruction_notes,
            payee_financial_account,
        } = payment;
        self.id(InvoiceField::PaymentMeansCode, payment_means_type_code);
        for note in instruction_notes {
            self.free(InvoiceField::PaymentInstruction, note);
        }
        if let Some(PaymentAccount {
            payment_account_identifier,
            payment_terms,
        }) = payee_financial_account
        {
            self.optional(InvoiceField::PaymentAccount, payment_account_identifier);
            self.optional(InvoiceField::PaymentAccount, payment_terms);
        }
    }

    fn line_item(&mut self, line: &mut LineItem) {
        let LineItem {
            id,
            description,
            unit_code,
            price_base_unit,
            seller_item_id,
            buyer_item_id,
            standard_item_id,
            document_references,
            adjustments,
            exemption,
            tax_subtotals,
            omitted_tax_amount: _,
            omitted_gross_amount: _,
            omitted_vat_rate: _,
            price_base_quantity: _,
            price_discount: _,
            gross_price: _,
            quantity: _,
            unit_price: _,
            total_amount: _,
            vat_rate: _,
            vat_amount: _,
            vat_category: _,
        } = line;
        if let Some(id) = id {
            self.id(InvoiceField::LineItemId, id);
        }
        for (field, id) in [
            (InvoiceField::LineItemSellerIdentifier, seller_item_id),
            (InvoiceField::LineItemBuyerIdentifier, buyer_item_id),
            (InvoiceField::LineItemStandardIdentifier, standard_item_id),
        ] {
            if let Some(id) = id {
                self.other_id(field, id);
            }
        }
        for reference in document_references {
            self.reference(InvoiceField::LineItemDocumentReferenceId, reference);
        }
        self.name(InvoiceField::LineItemDescription, description);
        // Empty means that the line has no unit code.
        if !unit_code.is_empty() {
            self.id(InvoiceField::LineItemUnitCode, unit_code);
        }
        if let Some(unit) = price_base_unit {
            self.id(InvoiceField::LineItemPriceBaseQuantityUnitCode, unit);
        }
        for entry in adjustments {
            self.adjustment(entry.field(), entry.adjustment());
        }
        self.exemption(exemption);
        for breakdown in tax_subtotals {
            self.exemption(&breakdown.exemption);
        }
    }
}
