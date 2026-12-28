//! Invoice builder and view types.
use super::{
    Buyer, ChainPosition, CurrencyCode, InvoiceData, InvoiceError, InvoiceField, InvoiceFlags,
    InvoiceHash, InvoiceNote, InvoiceTotals, InvoiceType, InvoiceUuid, IssueTimestamp, LineItem,
    Seller, ValidationError, ValidationIssue, ValidationKind, VatCategory,
    line_builder::{amount_out_of_range, check_supplied},
    validation::integrity::IntegrityError,
};
use crate::Decimal;
use crate::invoice::sign::{InvoiceSigner, SignedProperties, SigningError};

/// An invoice with computed totals and the implemented builder field checks.
///
/// XML imports also check the supported supplied amounts against computed values.
/// This type does not establish XSD conformance, full business-rule compliance,
/// or signature authenticity.
#[derive(Clone, PartialEq)]
pub struct FinalizedInvoice {
    data: InvoiceData,
    pub(crate) totals: InvoiceTotals,
}

// Manual impl: the derived one would print the whole invoice into a log.
impl std::fmt::Debug for FinalizedInvoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FinalizedInvoice")
            .field("uuid", self.data.uuid())
            .finish_non_exhaustive()
    }
}

/// An invoice carrying signature material, QR payload, and signed XML.
///
/// Produced by local signing or imported with local signature and QR integrity checks.
/// It does not establish certificate issuer trust, clearance, or business-rule compliance.
///
/// Formatting signed XML is intentionally unavailable:
/// ```compile_fail
/// use fatoora_core::invoice::{SignedInvoice, xml::XmlFormat};
/// fn reformat(invoice: &SignedInvoice) {
///     invoice.to_xml_with_format(XmlFormat::Compact);
/// }
/// ```
#[derive(Clone, PartialEq)]
pub struct SignedInvoice {
    finalized: FinalizedInvoice,
    signed_properties: SignedProperties,
    certificate: crate::certificate::Certificate,
    qr_code: String,
    signed_xml: String,
}

// Manual impl: the derived one would print the whole invoice into a log.
impl std::fmt::Debug for SignedInvoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SignedInvoice")
            .field("uuid", self.uuid())
            .field("invoice_hash", self.invoice_hash())
            .finish_non_exhaustive()
    }
}

/// Builder that checks selected fields and computes invoice totals.
///
/// Configuration methods consume and return the builder. Chain them or reassign
/// the result when configuring conditionally. `build(self)` moves owned fields
/// into the invoice and consumes the builder even when validation fails.
///
/// # Examples
/// ```rust,no_run
/// use fatoora_core::invoice::{
///     ChainPosition, InvoiceBuilder, InvoiceSubType, InvoiceType, LineItem, PaymentMeans,
///     VatCategory, Seller,
/// };
///
/// let seller: Seller = unimplemented!();
/// let invoice = InvoiceBuilder::new(InvoiceType::Tax(InvoiceSubType::Simplified))
///     .id("INV-1")
///     .uuid("uuid-1".parse()?)
///     .issue_datetime("2024-01-01T12:30:00Z".parse()?)
///     .currency("SAR".parse()?)
///     .chain_position(ChainPosition::first())
///     .seller(seller)
///     .payment_means(PaymentMeans::new("10"))
///     .line_item(LineItem::new("Item", 1.into(), "PCE", 100.into(), 15.into(), VatCategory::Standard)?)
///     .build()?;
/// # let _ = invoice;
/// use fatoora_core::invoice::InvoiceError;
/// # Ok::<(), InvoiceError>(())
/// ```
///
/// A configuration call moves the builder:
/// ```compile_fail
/// use fatoora_core::invoice::{InvoiceBuilder, InvoiceType, InvoiceSubType};
/// let builder = InvoiceBuilder::new(InvoiceType::Tax(InvoiceSubType::Simplified));
/// let configured = builder.id("INV-1");
/// let invoice = builder.build(); // builder was moved into id()
/// ```
#[must_use = "builder methods return the updated builder"]
#[derive(Clone)]
pub struct InvoiceBuilder {
    invoice_type: InvoiceType,
    id: Option<String>,
    uuid: Option<InvoiceUuid>,
    issue_datetime: Option<IssueTimestamp>,
    currency: Option<CurrencyCode>,
    tax_currency: Option<super::CurrencyCode>,
    tax_currency_amount: Option<Decimal>,
    previous_invoice_hash: Option<InvoiceHash>,
    invoice_counter: Option<u64>,
    chain_position: Option<ChainPosition>,
    notes: Vec<InvoiceNote>,
    billing_references: Vec<super::OriginalInvoiceRef>,
    purchase_order_id: Option<String>,
    contract_id: Option<String>,
    seller: Option<Seller>,
    buyer: Option<Buyer>,
    delivery: Option<super::Delivery>,
    line_items: Vec<LineItem>,
    payment_means: Vec<super::PaymentMeans>,
    // Goes onto the payment means in `build`.
    payment_instruction: Option<String>,
    // Added up from the prepayment lines in `build` if it is not set.
    prepaid_amount: Option<Decimal>,
    // The lines are those of an invoice that exists: see `imported`.
    imported: bool,
    payable_rounding_amount: Decimal,
    flags: InvoiceFlags,
    adjustments: Vec<(super::AdjustmentKind, super::DocumentAdjustment)>,
    exemptions: Vec<(VatCategory, Decimal, super::TaxExemption)>,
    supplied_breakdowns: Vec<super::VatBreakdown>,
    // The party of an identifier that was added before the party was set.
    identifier_without_party: Option<InvoiceField>,
}

// Manual impl: the derived one would print the whole invoice into a log.
impl std::fmt::Debug for InvoiceBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InvoiceBuilder")
            .field("uuid", &self.uuid)
            .finish_non_exhaustive()
    }
}

impl InvoiceBuilder {
    // COMPAT(1.0): callers of 0.8 use these four identifier methods; remove them and
    // `identifier_without_party`. `add_seller_identifier` and `add_buyer_identifier` of the bridge
    // stay, so they must then change the party themselves. Tests: `builder_additions.rs` and
    // `zatca_fields.rs`.
    /// Append an additional identifier to the seller that is set.
    ///
    /// The identifier belongs to that seller, so [`seller`](Self::seller) replaces
    /// it too. `build` fails if no seller was set before this call.
    #[deprecated(
        since = "0.9.0",
        note = "add the identifier to the seller with `Party::identifier` before `seller`"
    )]
    pub fn seller_identifier(mut self, value: super::OtherId) -> Self {
        match self.seller.take() {
            Some(seller) => self.seller = Some(seller.identifier(value)),
            None => {
                self.identifier_without_party
                    .get_or_insert(InvoiceField::Seller);
            }
        }
        self
    }
    /// Append an additional identifier to the buyer that is set.
    ///
    /// The identifier belongs to that buyer, so [`buyer`](Self::buyer) replaces it
    /// too. `build` fails if no buyer was set before this call.
    #[deprecated(
        since = "0.9.0",
        note = "add the identifier to the buyer with `Party::identifier` before `buyer`"
    )]
    pub fn buyer_identifier(mut self, value: super::OtherId) -> Self {
        match self.buyer.take() {
            Some(buyer) => self.buyer = Some(buyer.identifier(value)),
            None => {
                self.identifier_without_party
                    .get_or_insert(InvoiceField::Buyer);
            }
        }
        self
    }

    /// Append several identifiers to the seller that is set, in iteration order.
    #[deprecated(
        since = "0.9.0",
        note = "add the identifiers to the seller with `Party::identifier` before `seller`"
    )]
    #[allow(deprecated)]
    pub fn seller_identifiers(self, values: impl IntoIterator<Item = super::OtherId>) -> Self {
        values.into_iter().fold(self, Self::seller_identifier)
    }

    /// Append several identifiers to the buyer that is set, in iteration order.
    #[deprecated(
        since = "0.9.0",
        note = "add the identifiers to the buyer with `Party::identifier` before `buyer`"
    )]
    #[allow(deprecated)]
    pub fn buyer_identifiers(self, values: impl IntoIterator<Item = super::OtherId>) -> Self {
        values.into_iter().fold(self, Self::buyer_identifier)
    }

    /// Preserve a supplied VAT breakdown after checking the applicable arithmetic.
    ///
    /// Appends; each call adds another supplied breakdown.
    pub fn vat_breakdown(mut self, value: super::VatBreakdown) -> Self {
        self.supplied_breakdowns.push(value);
        self
    }

    /// Append a document-level allowance (`cac:AllowanceCharge` with
    /// `cbc:ChargeIndicator` `false`); validation occurs in `build`.
    ///
    /// This is the way to add document-level allowances. Each entry carries its own
    /// amount or percentage calculation, reason, reason code and VAT category and rate.
    ///
    /// Appends; allowances and charges keep their relative call order.
    ///
    /// # Examples
    /// ```rust
    /// use fatoora_core::invoice::{
    ///     Adjustment, DocumentAdjustment, InvoiceBuilder, InvoiceSubType, InvoiceType,
    ///     VatCategory,
    /// };
    ///
    /// let builder = InvoiceBuilder::new(InvoiceType::Tax(InvoiceSubType::Simplified))
    ///     .allowance(
    ///         DocumentAdjustment::new(
    ///             Adjustment::amount(10.into()),
    ///             VatCategory::Standard,
    ///             15.into(),
    ///         )
    ///         .with_reason("Loyalty discount"),
    ///     )
    ///     .charge(
    ///         DocumentAdjustment::new(
    ///             Adjustment::percent_of(100.into(), 5.into()),
    ///             VatCategory::Standard,
    ///             15.into(),
    ///         )
    ///         .with_reason_code("FC"),
    ///     );
    /// # let _ = builder;
    /// ```
    pub fn allowance(mut self, adjustment: super::DocumentAdjustment) -> Self {
        self.adjustments
            .push((super::AdjustmentKind::Allowance, adjustment));
        self
    }
    /// Append a document-level charge (`cac:AllowanceCharge` with
    /// `cbc:ChargeIndicator` `true`); validation occurs in `build`.
    ///
    /// This is the way to add document-level charges; see [`allowance`](Self::allowance).
    ///
    /// Appends; allowances and charges keep their relative call order.
    pub fn charge(mut self, adjustment: super::DocumentAdjustment) -> Self {
        self.adjustments
            .push((super::AdjustmentKind::Charge, adjustment));
        self
    }
    /// Append a document-level allowance or charge that was read from an invoice with
    /// [`InvoiceData::adjustments`], or made with [`AllowanceCharge::new`](super::AllowanceCharge::new).
    ///
    /// The entry says itself whether it is an allowance or a charge. All its other values are
    /// kept too, and `build` checks them again.
    ///
    /// Appends; allowances and charges keep their relative call order.
    ///
    /// # Examples
    /// ```rust
    /// use fatoora_core::invoice::{FinalizedInvoice, InvoiceBuilder};
    ///
    /// /// Copies the discounts and charges of an invoice.
    /// fn copy_adjustments(builder: InvoiceBuilder, source: &FinalizedInvoice) -> InvoiceBuilder {
    ///     let entries = source.data().adjustments().iter().cloned();
    ///     entries.fold(builder, InvoiceBuilder::adjustment)
    /// }
    /// ```
    pub fn adjustment(mut self, entry: super::AllowanceCharge) -> Self {
        let kind = entry.kind();
        self.adjustments
            .push((kind, super::DocumentAdjustment::from_entry(entry)));
        self
    }
    /// Append payment means.
    ///
    /// Appends; earlier payment means are kept in call order.
    pub fn payment_means(mut self, value: super::PaymentMeans) -> Self {
        self.payment_means.push(value);
        self
    }
    /// Set the reason for a credit or debit note: the first instruction note of every payment
    /// means. In other invoices it only goes on the first payment means.
    ///
    /// ZATCA wants a note on every payment means of a credit or debit note (BR-KSA-17).
    ///
    /// The payment means can be added before or after this call, and their own notes follow this
    /// one. If a payment means already starts with the same text, it is not repeated there.
    /// `build` fails if there is no payment means.
    ///
    /// Replaces the note of an earlier call, but no note of a payment means.
    pub fn payment_instruction(mut self, instruction: impl Into<String>) -> Self {
        self.payment_instruction = Some(instruction.into());
        self
    }
    /// Keeps the VAT amounts of prepayment lines as the XML of an existing invoice states them.
    pub(super) fn imported(mut self) -> Self {
        self.imported = true;
        self
    }

    /// Set the prepaid amount, which reduces the amount to pay.
    ///
    /// Not needed with [prepayment lines](super::LineItem::prepayment): `build` adds up what they
    /// state. A value that is set, also zero, is checked against that sum. It must be equal.
    ///
    /// Replaces any previously set value.
    pub fn prepaid_amount(mut self, amount: Decimal) -> Self {
        self.prepaid_amount = Some(amount);
        self
    }
    /// Set the payable rounding amount.
    ///
    /// Replaces any previously set value.
    pub fn payable_rounding_amount(mut self, amount: Decimal) -> Self {
        self.payable_rounding_amount = amount;
        self
    }

    /// Set the tax currency and its tax amount.
    ///
    /// Replaces any previously set tax currency and amount.
    pub fn tax_currency(mut self, currency: super::CurrencyCode, amount: Decimal) -> Self {
        self.tax_currency = Some(currency);
        self.tax_currency_amount = Some(amount);
        self
    }

    /// Append a VAT exemption reason for a category and rate.
    ///
    /// Appends; conflicting exemptions for the same category and rate fail in `build`.
    pub fn tax_exemption(
        mut self,
        category: VatCategory,
        rate: Decimal,
        exemption: super::TaxExemption,
    ) -> Self {
        self.exemptions.push((category, rate, exemption));
        self
    }
    /// Set the delivery information.
    ///
    /// Replaces any previously set value.
    pub fn delivery(mut self, delivery: super::Delivery) -> Self {
        self.delivery = Some(delivery);
        self
    }

    /// Create a builder with the invoice type.
    ///
    /// All optional fields start unset and all collections start empty.
    pub fn new(invoice_type: InvoiceType) -> Self {
        Self {
            invoice_type,
            id: None,
            uuid: None,
            issue_datetime: None,
            currency: None,
            tax_currency: None,
            tax_currency_amount: None,
            previous_invoice_hash: None,
            invoice_counter: None,
            chain_position: None,
            billing_references: Vec::new(),
            notes: Vec::new(),
            purchase_order_id: None,
            contract_id: None,
            seller: None,
            buyer: None,
            delivery: None,
            line_items: Vec::new(),
            payment_means: Vec::new(),
            payment_instruction: None,
            prepaid_amount: None,
            imported: false,
            payable_rounding_amount: Decimal::ZERO,
            flags: InvoiceFlags::empty(),
            adjustments: Vec::new(),
            exemptions: Vec::new(),
            supplied_breakdowns: Vec::new(),
            identifier_without_party: None,
        }
    }

    /// Set the invoice ID.
    ///
    /// Replaces any previously set value.
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Set the invoice UUID (`cbc:UUID`).
    ///
    /// Parse a string with [`InvoiceUuid::parse`]; with the `uuid` feature a
    /// `uuid::Uuid` converts via `From`. Replaces any previously set value.
    pub fn uuid(mut self, uuid: InvoiceUuid) -> Self {
        self.uuid = Some(uuid);
        self
    }

    /// Set the issue time, in Riyadh time or UTC; `cbc:IssueDate` and `cbc:IssueTime` are
    /// written as stated.
    ///
    /// Use Riyadh time: between 00:00 and 03:00 there, the UTC date is the day before, which
    /// can be in another tax period. Parse a string with [`IssueTimestamp::parse`]; with the
    /// `chrono` feature a `chrono::DateTime` in any time zone converts to Riyadh time via
    /// `From`. Replaces any previously set value.
    pub fn issue_datetime(mut self, issue_datetime: IssueTimestamp) -> Self {
        self.issue_datetime = Some(issue_datetime);
        self
    }

    /// Set the document currency (`cbc:DocumentCurrencyCode`).
    ///
    /// Parse an ISO 4217 code with [`CurrencyCode::parse`]. Replaces any previously set value.
    pub fn currency(mut self, currency: CurrencyCode) -> Self {
        self.currency = Some(currency);
        self
    }

    /// Set the invoice counter and the previous invoice hash together.
    ///
    /// Use this instead of [`invoice_counter`](Self::invoice_counter) and
    /// [`previous_invoice_hash`](Self::previous_invoice_hash). If one of them is
    /// also set, before or after this call, to a value other than the position's,
    /// [`build`](Self::build) fails with a [`ValidationKind::Mismatch`] issue for
    /// that field. Replaces any previously set position.
    pub fn chain_position(mut self, position: ChainPosition) -> Self {
        self.chain_position = Some(position);
        self
    }

    /// Set the previous invoice hash (PIH): the hash of the invoice this device issued
    /// before this one, whatever its type and whether or not ZATCA accepted it.
    ///
    /// Take it from [`SignedInvoice::invoice_hash`] of that invoice, or parse the
    /// text you stored with [`InvoiceHash::parse`]. Do not pass a checksum of the
    /// XML file. The builder does not check the value. Replaces any previously set value.
    pub fn previous_invoice_hash(mut self, hash: InvoiceHash) -> Self {
        self.previous_invoice_hash = Some(hash);
        self
    }

    /// Set the invoice counter value.
    ///
    /// Replaces any previously set value.
    pub fn invoice_counter(mut self, counter: u64) -> Self {
        self.invoice_counter = Some(counter);
        self
    }

    /// Set the seller.
    ///
    /// Replaces any previously set seller as a whole, with its identifiers. Give
    /// the seller more identifiers with [`Party::identifier`](super::Party::identifier).
    pub fn seller(mut self, seller: Seller) -> Self {
        self.seller = Some(seller);
        self
    }

    /// Append a billing reference to an original invoice.
    ///
    /// Appends; earlier references are kept in call order.
    pub fn billing_reference(mut self, reference: super::OriginalInvoiceRef) -> Self {
        self.billing_references.push(reference);
        self
    }

    /// Append several billing references, preserving iteration order.
    ///
    /// Appends; equivalent to calling [`billing_reference`](Self::billing_reference)
    /// for each reference.
    pub fn billing_references(
        self,
        references: impl IntoIterator<Item = super::OriginalInvoiceRef>,
    ) -> Self {
        references.into_iter().fold(self, Self::billing_reference)
    }
    /// Set the purchase order ID, which must not be blank. Without an order, leave out the call.
    ///
    /// Replaces any previously set value.
    pub fn purchase_order_id(mut self, value: impl Into<String>) -> Self {
        self.purchase_order_id = Some(value.into());
        self
    }
    /// Set the contract ID, which must not be blank. Without a contract, leave out the call.
    ///
    /// Replaces any previously set value.
    pub fn contract_id(mut self, value: impl Into<String>) -> Self {
        self.contract_id = Some(value.into());
        self
    }
    /// Append an invoice note.
    ///
    /// Appends; earlier notes are kept in call order.
    pub fn note(mut self, note: InvoiceNote) -> Self {
        self.notes.push(note);
        self
    }

    /// Append several invoice notes, preserving iteration order.
    ///
    /// Appends; equivalent to calling [`note`](Self::note) for each note.
    pub fn notes(self, notes: impl IntoIterator<Item = InvoiceNote>) -> Self {
        notes.into_iter().fold(self, Self::note)
    }

    /// Set the buyer.
    ///
    /// Replaces any previously set buyer as a whole, with its identifiers. Give
    /// the buyer more identifiers with [`Party::identifier`](super::Party::identifier).
    pub fn buyer(mut self, buyer: Buyer) -> Self {
        self.buyer = Some(buyer);
        self
    }

    // COMPAT(1.0): callers of 0.8 use `InvoiceBuilder::vat_category`; remove it.
    /// Does nothing: an invoice has no VAT category of its own.
    ///
    /// Every line and document-level allowance or charge has one, and
    /// [`InvoiceTotals::vat_breakdown`] has the totals for each.
    #[deprecated(
        since = "0.9.0",
        note = "remove the call: it has no effect, because every line has its own VAT category"
    )]
    pub fn vat_category(self, _vat_category: VatCategory) -> Self {
        self
    }

    /// Append a line item, preserving insertion order.
    ///
    /// Appends; earlier line items are kept.
    pub fn line_item(mut self, line_item: super::LineItem) -> Self {
        self.line_items.push(line_item);
        self
    }

    /// Append several line items, preserving iteration order.
    ///
    /// Appends; equivalent to calling [`line_item`](Self::line_item) for each item.
    pub fn line_items(self, line_items: impl IntoIterator<Item = super::LineItem>) -> Self {
        line_items.into_iter().fold(self, Self::line_item)
    }

    /// Set the invoice flags.
    ///
    /// Replaces any previously set flags rather than merging them.
    pub fn flags(mut self, flags: InvoiceFlags) -> Self {
        self.flags = flags;
        self
    }

    /// Run the implemented field checks and compute totals.
    ///
    /// Checks include required fields, supported formats, numeric ranges, and
    /// selected amount consistency checks. An identifier that is set must not be blank, and at
    /// least one line or document-level charge must be for something else than a
    /// [prepayment](super::LineItem::prepayment). This does not run XSD validation,
    /// full business rules, or signature verification.
    ///
    /// The VAT amounts of [prepayment lines](super::LineItem::prepayment) are checked too, also
    /// in a line that was read from another invoice. A wrong one is a
    /// [`ValidationKind::Mismatch`] issue for [`InvoiceField::VatBreakdownTaxAmount`], with the
    /// index of the line.
    ///
    /// # Errors
    /// Returns [`InvoiceError::Validation`] when required fields are missing or invalid,
    /// or [`InvoiceError::Decimal`] if an amount calculation overflows.
    ///
    /// # Panics
    /// Does not panic in practice. Internal `expect` calls unwrap required fields only after
    /// every missing or invalid required field has been reported as an error, so they are
    /// unreachable.
    ///
    /// Consumes the builder.
    pub fn build(mut self) -> Result<FinalizedInvoice, InvoiceError> {
        // Conversion errors are reported with the other adjustment checks below,
        // after the field checks.
        let entries: Vec<_> = std::mem::take(&mut self.adjustments)
            .into_iter()
            .map(|(kind, adjustment)| adjustment.into_entry(kind))
            .collect();

        for (index, line) in self.line_items.iter_mut().enumerate() {
            if line.id.is_none() {
                line.id = Some((index + 1).to_string());
            }
        }

        let mut issues = Vec::new();
        if let Some(position) = self.chain_position.take() {
            issues = position.mismatches(self.invoice_counter, self.previous_invoice_hash.as_ref());
            self.invoice_counter = Some(position.invoice_counter());
            self.previous_invoice_hash = Some(position.previous_invoice_hash().clone());
        }
        let mut push_issue = |field: InvoiceField, kind: ValidationKind, line_item_index| {
            issues.push(ValidationIssue::new(field, kind, line_item_index));
        };

        for reference in &self.billing_references {
            if reference.id().trim().is_empty() {
                push_issue(InvoiceField::OriginalInvoiceId, ValidationKind::Empty, None);
            }
        }
        match self.id.as_deref() {
            None => push_issue(InvoiceField::Id, ValidationKind::Missing, None),
            Some(value) if value.trim().is_empty() => {
                push_issue(InvoiceField::Id, ValidationKind::Empty, None)
            }
            _ => {}
        }
        let blank = |id: &Option<String>| id.as_ref().is_some_and(|id| id.trim().is_empty());
        let blank_id = |ids: Option<&[super::OtherId]>| {
            ids.is_some_and(|ids| ids.iter().any(super::OtherId::is_blank))
        };
        for (field, blank) in [
            (
                InvoiceField::PurchaseOrderId,
                blank(&self.purchase_order_id),
            ),
            (InvoiceField::ContractId, blank(&self.contract_id)),
            (
                InvoiceField::SellerIdentifier,
                blank_id(self.seller.as_ref().map(super::Party::identifiers)),
            ),
            (
                InvoiceField::BuyerIdentifier,
                blank_id(self.buyer.as_ref().map(super::Party::identifiers)),
            ),
        ] {
            if blank {
                push_issue(field, ValidationKind::Empty, None);
            }
        }
        if self.uuid.is_none() {
            push_issue(InvoiceField::Uuid, ValidationKind::Missing, None);
        }
        if self.issue_datetime.is_none() {
            push_issue(InvoiceField::IssueDateTime, ValidationKind::Missing, None);
        }
        if self.currency.is_none() {
            push_issue(InvoiceField::Currency, ValidationKind::Missing, None);
        }
        if self.previous_invoice_hash.is_none() {
            push_issue(
                InvoiceField::PreviousInvoiceHash,
                ValidationKind::Missing,
                None,
            );
        }
        if self.invoice_counter.is_none() {
            push_issue(InvoiceField::InvoiceCounter, ValidationKind::Missing, None);
        }
        if self.seller.is_none() {
            push_issue(InvoiceField::Seller, ValidationKind::Missing, None);
        }
        for payment in &self.payment_means {
            if payment.payment_means_type_code.trim().is_empty() {
                push_issue(InvoiceField::PaymentMeansCode, ValidationKind::Empty, None);
            }
        }
        if let Some(note) = self.payment_instruction.take() {
            if self.payment_means.is_empty() {
                push_issue(
                    InvoiceField::PaymentMeansCode,
                    ValidationKind::Missing,
                    None,
                );
            }
            let count = match self.invoice_type {
                InvoiceType::CreditNote(_) | InvoiceType::DebitNote(_) => self.payment_means.len(),
                InvoiceType::Tax(_) | InvoiceType::Prepayment(_) => 1,
            };
            for payment in self.payment_means.iter_mut().take(count) {
                // Payment means copied from another invoice can start with this note already.
                if payment.instruction_notes.first() != Some(&note) {
                    payment.instruction_notes.insert(0, note.clone());
                }
            }
        }
        if self.line_items.is_empty() {
            push_issue(InvoiceField::LineItems, ValidationKind::Missing, None);
        } else {
            for (idx, item) in self.line_items.iter().enumerate() {
                let mut push_issue = |field: InvoiceField, kind: ValidationKind| {
                    issues.push(ValidationIssue::new(field, kind, Some(idx)));
                };
                if item.id().is_some_and(|id| id.trim().is_empty()) {
                    push_issue(InvoiceField::LineItemId, ValidationKind::Empty);
                }
                for field in item.blank_identifiers() {
                    push_issue(field, ValidationKind::Empty);
                }
                for reference in item.document_references() {
                    if reference.id().trim().is_empty() {
                        push_issue(
                            InvoiceField::LineItemDocumentReferenceId,
                            ValidationKind::Empty,
                        );
                    }
                }
                if item.description().trim().is_empty() {
                    push_issue(InvoiceField::LineItemDescription, ValidationKind::Empty);
                }
                if item.quantity() < Decimal::ZERO {
                    push_issue(InvoiceField::LineItemQuantity, ValidationKind::OutOfRange);
                }
                if item.unit_price() < Decimal::ZERO {
                    push_issue(InvoiceField::LineItemUnitPrice, ValidationKind::OutOfRange);
                }
                if item.total_amount() < Decimal::ZERO {
                    push_issue(
                        InvoiceField::LineItemTotalAmount,
                        ValidationKind::OutOfRange,
                    );
                }
                if item.vat_rate() < Decimal::ZERO
                    || item.vat_rate() > Decimal::from(100)
                    || item.vat_rate().scale() > 2
                {
                    push_issue(InvoiceField::LineItemVatRate, ValidationKind::OutOfRange);
                }
                if item.vat_amount() < Decimal::ZERO {
                    push_issue(InvoiceField::LineItemVatAmount, ValidationKind::OutOfRange);
                }
                if let Some(field) = item.tax_presence_error() {
                    push_issue(field, ValidationKind::OutOfRange);
                }
                if item.vat_amount().scale() > 2 {
                    push_issue(InvoiceField::LineItemVatAmount, ValidationKind::OutOfRange);
                }
                if item.vat_category() != VatCategory::Standard && item.vat_rate() != Decimal::ZERO
                {
                    push_issue(InvoiceField::LineItemVatRate, ValidationKind::Mismatch);
                }
                if item.is_prepayment_adjustment() {
                    let amounts = [
                        (InvoiceField::LineItemQuantity, item.quantity()),
                        (InvoiceField::LineItemUnitPrice, item.unit_price()),
                        (InvoiceField::LineItemTotalAmount, item.total_amount()),
                        (InvoiceField::LineItemVatAmount, item.vat_amount()),
                    ];
                    let adjustments = item
                        .adjustments()
                        .iter()
                        .filter_map(|a| Some((a.field(), a.value().ok()?)));
                    issues.extend(
                        amounts
                            .into_iter()
                            .chain(adjustments)
                            .filter(|(_, amount)| *amount != Decimal::ZERO)
                            .map(|(field, amount)| ValidationIssue {
                                line_item_index: Some(idx),
                                ..ValidationIssue::mismatch(field, amount, Decimal::ZERO)
                            }),
                    );
                }
                // The check above has reported this total already.
                let reported =
                    item.is_prepayment_adjustment() && item.total_amount() != Decimal::ZERO;
                let net = item.expected_net().and_then(|expected| {
                    if reported {
                        return Ok(());
                    }
                    check_supplied(
                        InvoiceField::LineItemTotalAmount,
                        item.total_amount(),
                        expected,
                        "0.01".parse()?,
                    )
                });
                let paid = item
                    .tax_subtotals()
                    .iter()
                    .filter(|_| item.is_prepayment_adjustment() && !self.imported)
                    .map(super::VatBreakdown::check_prepayment);
                for result in std::iter::once(net).chain(paid) {
                    match result.map_err(|error| error.at_line(idx)) {
                        Err(InvoiceError::Validation(error)) => issues.extend(error.issues),
                        result => result?,
                    }
                }
                item.total_amount().add(item.vat_amount())?;
            }
        }
        if !issues.is_empty() {
            return Err(InvoiceError::Validation(ValidationError::new(issues)));
        }

        let adjustments = entries.into_iter().collect::<Result<Vec<_>, _>>()?;
        // An identifier was added while its party was not set.
        if let Some(party) = self.identifier_without_party {
            return Err(ValidationError::new(vec![ValidationIssue::new(
                party,
                ValidationKind::Missing,
                None,
            )])
            .into());
        }
        let issue_datetime = self.issue_datetime.expect("validated issue datetime");
        let mut invoice = InvoiceData {
            document_tax_first: false,
            invoice_type: self.invoice_type,
            id: self.id.expect("validated id"),
            uuid: self.uuid.expect("validated uuid"),
            issue_datetime,
            currency: self.currency.expect("validated currency"),
            tax_currency: self.tax_currency,
            tax_currency_amount: self.tax_currency_amount,
            previous_invoice_hash: self
                .previous_invoice_hash
                .expect("validated previous invoice hash"),
            invoice_counter: self.invoice_counter.expect("validated invoice counter"),
            billing_references: self.billing_references,
            notes: self.notes,
            purchase_order_id: self.purchase_order_id,
            contract_id: self.contract_id,
            seller: self.seller.expect("validated seller"),
            buyer: self.buyer,
            delivery: self.delivery,
            line_items: self.line_items,
            payment_means: self.payment_means,
            flags: self.flags,
            adjustments,
        };

        let issues: Vec<_> = [
            (
                InvoiceField::PrepaidAmount,
                self.prepaid_amount.is_some_and(amount_out_of_range),
            ),
            (
                InvoiceField::PayableRoundingAmount,
                self.payable_rounding_amount.scale() > 2,
            ),
            (
                InvoiceField::TaxCurrencyAmount,
                invoice.tax_currency_amount.is_some_and(amount_out_of_range),
            ),
        ]
        .into_iter()
        .filter(|(_, out_of_range)| *out_of_range)
        .map(|(field, _)| ValidationIssue::new(field, ValidationKind::OutOfRange, None))
        .collect();
        if !issues.is_empty() {
            return Err(ValidationError::new(issues).into());
        }
        let mut totals = InvoiceTotals::from_data(&invoice)?;
        if totals.groups.is_empty() {
            // Every line deducts an advance payment. An invoice needs a VAT breakdown (BR-CO-18).
            return Err(ValidationError::new(vec![ValidationIssue::new(
                InvoiceField::LineItems,
                ValidationKind::Missing,
                None,
            )])
            .into());
        }
        let mut seen_groups = Vec::new();
        for supplied in self.supplied_breakdowns {
            let key = (supplied.category, supplied.rate);
            if seen_groups.contains(&key) {
                return Err(ValidationError::new(vec![ValidationIssue::new(
                    InvoiceField::VatCategory,
                    ValidationKind::Mismatch,
                    None,
                )])
                .into());
            }
            seen_groups.push(key);
            let expected = totals
                .groups
                .iter_mut()
                .find(|g| (g.category, g.rate) == key)
                .ok_or_else(|| {
                    ValidationError::new(vec![ValidationIssue::new(
                        InvoiceField::VatCategory,
                        ValidationKind::Mismatch,
                        None,
                    )])
                })?;
            supplied.check_against(expected, invoice.line_items.len())?;
            *expected = supplied;
        }
        totals.tax_amount = totals
            .groups
            .iter()
            .try_fold(Decimal::ZERO, |sum, g| sum.add(g.tax_amount))?;
        totals.tax_inclusive_amount = totals.taxable_amount.add(totals.tax_amount)?;
        if invoice.tax_currency.as_ref() == Some(&invoice.currency)
            && let Some(amount) = invoice.tax_currency_amount
        {
            check_supplied(
                InvoiceField::TaxCurrencyAmount,
                amount,
                totals.tax_amount,
                Decimal::ZERO,
            )?;
        }
        if invoice.tax_currency.is_none() {
            invoice.tax_currency = Some(invoice.currency.clone());
        }
        if invoice.tax_currency_amount.is_none() {
            invoice.tax_currency_amount = Some(totals.tax_amount);
        }

        let prepayments: Vec<_> = invoice
            .line_items
            .iter()
            .filter(|l| l.is_prepayment_adjustment())
            .collect();
        let expected = prepayments
            .iter()
            .flat_map(|l| l.tax_subtotals())
            .try_fold(Decimal::ZERO, |sum, g| {
                sum.add(g.taxable_amount)?.add(g.tax_amount)
            })?;
        let prepaid = self.prepaid_amount.unwrap_or(expected);
        if !prepayments.is_empty() {
            check_supplied(
                InvoiceField::PrepaidAmount,
                prepaid,
                expected,
                Decimal::ZERO,
            )?;
        }
        totals.prepaid_amount = prepaid;
        totals.payable_rounding_amount = self.payable_rounding_amount;
        totals.payable_amount = totals
            .tax_inclusive_amount
            .sub(prepaid)?
            .add(self.payable_rounding_amount)?;
        let mut assigned = Vec::new();
        for (category, rate, exemption) in self.exemptions {
            if let Some((_, _, previous)) = assigned
                .iter()
                .find(|(c, r, _)| *c == category && *r == rate)
            {
                if previous != &exemption {
                    return Err(ValidationError::new(vec![ValidationIssue::new(
                        InvoiceField::TaxExemption,
                        ValidationKind::Mismatch,
                        None,
                    )])
                    .into());
                }
            } else {
                assigned.push((category, rate, exemption.clone()));
            }
            let group = totals
                .groups
                .iter_mut()
                .find(|g| g.category == category && g.rate == rate)
                .ok_or_else(|| {
                    ValidationError::new(vec![ValidationIssue::new(
                        InvoiceField::VatCategory,
                        ValidationKind::Mismatch,
                        None,
                    )])
                })?;
            if seen_groups.contains(&(category, rate)) && group.exemption != exemption {
                return Err(ValidationError::new(vec![ValidationIssue::new(
                    InvoiceField::TaxExemption,
                    ValidationKind::Mismatch,
                    None,
                )])
                .into());
            }
            group.exemption = exemption;
        }
        Ok(FinalizedInvoice {
            totals,
            data: invoice,
        })
    }
}

impl FinalizedInvoice {
    pub(super) fn preserve_import_tax_layout(
        &mut self,
        currency: Option<super::CurrencyCode>,
        accounting_total: bool,
        document_first: bool,
    ) {
        self.data.tax_currency = currency;
        if !accounting_total {
            self.data.tax_currency_amount = None;
        }
        self.data.document_tax_first = document_first;
    }
    pub(super) fn refresh_accounting_tax(&mut self) {
        if self.data.tax_currency.as_ref() == Some(&self.data.currency) {
            self.data.tax_currency_amount = Some(self.totals.tax_amount);
        }
    }

    /// Access the underlying invoice data.
    pub fn data(&self) -> &InvoiceData {
        &self.data
    }

    /// Totals computed by [`InvoiceBuilder::build`].
    pub fn totals(&self) -> &InvoiceTotals {
        &self.totals
    }

    /// Return an error unless the invoice has the counter and previous hash of `position`.
    ///
    /// Compares the two values only. It does not validate the invoice, and it cannot tell
    /// whether another invoice already took this position.
    ///
    /// # Errors
    /// Returns [`InvoiceError::Validation`] with a [`ValidationKind::Mismatch`] issue for
    /// [`InvoiceField::InvoiceCounter`], [`InvoiceField::PreviousInvoiceHash`], or both.
    pub fn ensure_chain_position(&self, position: &ChainPosition) -> Result<(), InvoiceError> {
        let issues = position.mismatches(
            Some(self.data.invoice_counter()),
            Some(self.data.previous_invoice_hash()),
        );
        if issues.is_empty() {
            Ok(())
        } else {
            Err(ValidationError::new(issues).into())
        }
    }

    /// Compute the invoice hash of the XML that [`to_xml`](Self::to_xml) writes.
    ///
    /// Signing does not change the hash, so the signed invoice has the same one, and the
    /// next invoice in the chain carries it as its
    /// [`previous_invoice_hash`](InvoiceBuilder::previous_invoice_hash).
    ///
    /// For an invoice parsed from XML, this is the hash of the regenerated XML, which can
    /// differ from the hash of the source. Hash the source text itself with
    /// [`compute_invoice_hash`](super::compute_invoice_hash).
    ///
    /// Each call writes and hashes the XML again.
    ///
    /// # Errors
    /// Returns [`SigningError::TooLarge`] if the invoice is above a limit of the library, and
    /// [`SigningError`] if XML serialization, parsing, or hashing fails.
    pub fn compute_invoice_hash(&self) -> Result<InvoiceHash, SigningError> {
        let xml = self.to_xml()?;
        super::compute_invoice_hash(&xml)
    }

    // COMPAT(1.0): callers of 0.8 use `FinalizedInvoice::hash`; remove it.
    /// The former name of [`compute_invoice_hash`](Self::compute_invoice_hash).
    ///
    /// # Errors
    /// The same as [`compute_invoice_hash`](Self::compute_invoice_hash).
    #[deprecated(since = "0.9.0", note = "renamed to `compute_invoice_hash`")]
    pub fn hash(&self) -> Result<InvoiceHash, SigningError> {
        self.compute_invoice_hash()
    }

    /// Sign the invoice with the provided signer.
    ///
    /// Produces signature material without running XSD or business-rule validation.
    ///
    /// # Errors
    /// Returns [`SigningError`] if signing or XML generation fails.
    pub fn sign(self, signer: &InvoiceSigner) -> Result<SignedInvoice, SigningError> {
        signer.sign(self, None)
    }

    /// [`sign`](Self::sign) at a time that you give, instead of the time of the system clock.
    ///
    /// The certificate must be valid at `at`, and `at` is the signing time that the signature
    /// states. Use it if your application decides with another clock, such as that of its
    /// database, so that signing and
    /// [`validate_for_issuance`](super::validation::Validator::validate_for_issuance) see
    /// the same instant, or to fix the time in a test. The issue time of the invoice is not
    /// changed.
    ///
    /// ```
    /// # fn run(invoice: fatoora_core::invoice::FinalizedInvoice, signer: &fatoora_core::invoice::sign::InvoiceSigner) -> Result<(), Box<dyn std::error::Error>> {
    /// let now = "2026-12-27T09:00:00+03:00".parse()?; // from your own clock
    /// let signed = invoice.sign_at(signer, now)?;
    /// # let _ = signed; Ok(()) }
    /// ```
    ///
    /// # Errors
    /// Returns [`SigningError`] if signing or XML generation fails, or the certificate is
    /// outside its validity period at `at`.
    pub fn sign_at(
        self,
        signer: &InvoiceSigner,
        at: super::sign::SigningInstant,
    ) -> Result<SignedInvoice, SigningError> {
        signer.sign(self, Some(at))
    }

    /// Prepare the invoice for signing by an external signer (HSM, KMS, ...).
    ///
    /// Sign the returned [`prehash`](super::sign::PendingInvoiceSignature::prehash)
    /// with the certificate's private key, then call `finish_der` or `finish_raw`.
    /// The invoice is copied, so it stays available to retry after a failed finish.
    ///
    /// # Errors
    /// Returns [`SigningError`] if XML generation fails, the certificate does not
    /// hold a secp256k1 key, or the certificate is outside its validity period.
    pub fn begin_signing(
        &self,
        certificate: &crate::certificate::Certificate,
    ) -> Result<super::sign::PendingInvoiceSignature, SigningError> {
        super::sign::PendingInvoiceSignature::prepare(self.clone(), certificate, None)
    }

    /// [`begin_signing`](Self::begin_signing) at a time that you give, instead of the time of
    /// the system clock: see [`sign_at`](Self::sign_at).
    ///
    /// # Errors
    /// Returns [`SigningError`] if XML generation fails, the certificate does not
    /// hold a secp256k1 key, or the certificate is outside its validity period at `at`.
    pub fn begin_signing_at(
        &self,
        certificate: &crate::certificate::Certificate,
        at: super::sign::SigningInstant,
    ) -> Result<super::sign::PendingInvoiceSignature, SigningError> {
        super::sign::PendingInvoiceSignature::prepare(self.clone(), certificate, Some(at))
    }

    pub(crate) fn sign_with_bundle(
        self,
        signed_properties: SignedProperties,
        signed_xml: String,
    ) -> Result<SignedInvoice, IntegrityError> {
        let (qr_code, certificate) = super::validation::integrity::verify_signed(&signed_xml)?;
        Ok(SignedInvoice {
            finalized: self,
            signed_properties,
            certificate,
            qr_code,
            signed_xml,
        })
    }
}

impl SignedInvoice {
    /// Access the underlying invoice data.
    pub fn data(&self) -> &InvoiceData {
        self.finalized.data()
    }

    /// Totals of the underlying finalized invoice.
    pub fn totals(&self) -> &InvoiceTotals {
        self.finalized.totals()
    }

    /// Return an error unless the invoice has the counter and previous hash of `position`.
    ///
    /// Compares the two values only. It does not validate the invoice or its signature,
    /// and it cannot tell whether another invoice already took this position.
    ///
    /// # Errors
    /// Returns [`InvoiceError::Validation`] with a [`ValidationKind::Mismatch`] issue for
    /// [`InvoiceField::InvoiceCounter`], [`InvoiceField::PreviousInvoiceHash`], or both.
    pub fn ensure_chain_position(&self, position: &ChainPosition) -> Result<(), InvoiceError> {
        self.finalized.ensure_chain_position(position)
    }

    /// Signature metadata (hashes, certificate details and signing time).
    pub fn signed_properties(&self) -> &SignedProperties {
        &self.signed_properties
    }

    /// The certificate in the signed XML, which the signature was verified with.
    pub(super) fn certificate(&self) -> &crate::certificate::Certificate {
        &self.certificate
    }

    /// Borrow the exact Base64 payload embedded in the retained XML.
    pub fn qr_code(&self) -> &str {
        &self.qr_code
    }

    /// Borrow the exact stored signed XML without reformatting it.
    pub fn xml(&self) -> &str {
        &self.signed_xml
    }

    /// Consume the invoice and return its stored XML without copying it.
    pub fn into_xml(self) -> String {
        self.signed_xml
    }

    /// Invoice UUID.
    pub fn uuid(&self) -> &InvoiceUuid {
        self.finalized.data().uuid()
    }

    /// The invoice hash stored in the signed XML, read without calculating anything.
    ///
    /// This is the hash that ZATCA receives with the invoice, and the hash that the next
    /// invoice in the chain passes to [`InvoiceBuilder::previous_invoice_hash`]. That
    /// stays true for a standard invoice after ZATCA has cleared it, because clearance
    /// does not change the hash.
    ///
    /// It always equals [`compute_invoice_hash`](Self::compute_invoice_hash): signing and
    /// [`from_xml`](Self::from_xml) fail unless the stored hash, the signature and the QR code
    /// match the XML, and a `SignedInvoice` cannot be changed afterwards. It does not prove
    /// that the signing certificate is trusted or that ZATCA accepted the invoice.
    pub fn invoice_hash(&self) -> &InvoiceHash {
        self.signed_properties.invoice_hash()
    }

    /// Compute the invoice hash again from the stored XML.
    ///
    /// The result always equals [`invoice_hash`](Self::invoice_hash),
    /// which costs nothing to read. Use this for an independent check; each call parses
    /// and hashes the XML.
    ///
    /// # Errors
    /// Returns [`SigningError`] if XML parsing or hashing fails.
    pub fn compute_invoice_hash(&self) -> Result<InvoiceHash, SigningError> {
        super::compute_invoice_hash(self.xml())
    }

    // COMPAT(1.0): callers of 0.8 use `SignedInvoice::hash`; remove it.
    /// The former name of [`compute_invoice_hash`](Self::compute_invoice_hash).
    ///
    /// # Errors
    /// The same as [`compute_invoice_hash`](Self::compute_invoice_hash).
    #[deprecated(
        since = "0.9.0",
        note = "renamed to `compute_invoice_hash`; `invoice_hash` returns the same value without calculating it"
    )]
    pub fn hash(&self) -> Result<InvoiceHash, SigningError> {
        self.compute_invoice_hash()
    }

    /// Base64 DER ECDSA signature over the invoice hash.
    pub fn signature(&self) -> &str {
        self.signed_properties.signature()
    }

    /// Base64 DER public key of the signing certificate.
    pub fn public_key(&self) -> &str {
        self.signed_properties.public_key()
    }

    /// Base64 signature value of the signing certificate, if available.
    pub fn zatca_key_signature(&self) -> Option<&str> {
        self.signed_properties.zatca_key_signature()
    }

    /// Base64-encode the stored signed XML, as submitted to the ZATCA API.
    pub fn to_xml_base64(&self) -> String {
        use base64ct::{Base64, Encoding};
        Base64::encode_string(self.signed_xml.as_bytes())
    }
}

pub(super) trait InvoiceView {
    /// Invoice data.
    fn data(&self) -> &InvoiceData;
    /// Computed totals.
    fn totals(&self) -> &InvoiceTotals;
    /// Optional QR payload.
    fn qr_code(&self) -> Option<&str>;
}

impl InvoiceView for FinalizedInvoice {
    fn data(&self) -> &InvoiceData {
        self.data()
    }

    fn totals(&self) -> &InvoiceTotals {
        self.totals()
    }

    fn qr_code(&self) -> Option<&str> {
        None
    }
}

impl InvoiceView for SignedInvoice {
    fn data(&self) -> &InvoiceData {
        self.data()
    }

    fn totals(&self) -> &InvoiceTotals {
        self.totals()
    }

    fn qr_code(&self) -> Option<&str> {
        Some(self.qr_code())
    }
}

#[cfg(test)]
mod legacy_serde_tests;
