//! Invoice construction and owned snapshots shared by all generated bindings.
use crate::common::ffi::BindingError;
use crate::common::{local_error, text};
use crate::validation::ffi::ZatcaValidationReport;
use fatoora_core::invoice as inv_core;

fn decimal(value: &[u8], label: &str) -> Result<fatoora_core::Decimal, Box<BindingError>> {
    fatoora_core::Decimal::parse(text(value)?).map_err(|e| crate::common::context_error(e, label))
}
/// An RFC 3339 time with any offset and fraction, for the argument `label`.
fn instant(
    value: &[u8],
    label: &str,
) -> Result<chrono::DateTime<chrono::FixedOffset>, Box<BindingError>> {
    chrono::DateTime::parse_from_rfc3339(text(value)?)
        .map_err(|_| local_error(1, &format!("{label} must be an RFC 3339 time")))
}
fn validate_zatca(
    xml: &[u8],
    options: &inv_core::validation::ZatcaValidationOptions,
) -> Result<Box<ZatcaValidationReport>, Box<BindingError>> {
    inv_core::validation::Validator::new()
        .validate_zatca(text(xml)?, options)
        .map(|report| Box::new(ZatcaValidationReport(report)))
        .map_err(crate::common::core_error)
}
struct PartyData {
    name: String,
    address: Option<inv_core::Address>,
    vat_id: Option<inv_core::VatId>,
    identifiers: Vec<inv_core::OtherId>,
}
/// Which parties an [`ffi::InvoiceBuilder`] has, so that an identifier is only
/// added to a party that is set.
#[derive(Default)]
pub(crate) struct PartiesSet {
    seller: bool,
    buyer: bool,
}
fn party<R: inv_core::PartyRole>(p: &inv_core::Party<R>) -> ffi::Party {
    ffi::Party(PartyData {
        name: p.name().into(),
        address: p.address().cloned(),
        vat_id: p.vat_id().cloned(),
        identifiers: p.identifiers().to_vec(),
    })
}

#[diplomat::bridge]
#[diplomat::abi_rename = "fatoora_{0}"]
#[diplomat::attr(cpp, namespace = "fatoora")]
pub mod ffi {
    use super::{PartyData, decimal, instant, inv_core, party, validate_zatca};
    use crate::common::ffi::BindingError;
    use crate::common::{
        boundary, core_error, local_error, optional_text, read_json, signing_instant, text, write,
        write_json, write_optional,
    };
    use crate::crypto::ffi::{Certificate, PendingInvoiceSignature, PendingXmlSignature};
    use crate::validation::ffi::{LocallyValidatedInvoice, ZatcaValidationReport};
    use diplomat_runtime::{DiplomatStr, DiplomatWrite};

    /// VAT category of a line, breakdown, or document-level adjustment.
    ///
    /// Discriminants match the `u8` codes used before 0.6.
    #[diplomat::enum_convert(inv_core::VatCategory)]
    #[derive(Debug, PartialEq, Eq)]
    pub enum VatCategory {
        /// UNCL5305 `E`.
        Exempt = 0,
        /// UNCL5305 `S`.
        Standard = 1,
        /// UNCL5305 `Z`.
        Zero = 2,
        /// UNCL5305 `O`.
        OutOfScope = 3,
    }

    /// Kind of invoice document (UNCL1001 type code).
    ///
    /// Discriminants match the `u8` codes used before 0.6.
    #[derive(Debug, PartialEq, Eq)]
    pub enum InvoiceTypeKind {
        /// Tax invoice (`388`).
        Tax = 0,
        /// Prepayment invoice (`386`).
        Prepayment = 1,
        /// Credit note (`381`).
        CreditNote = 2,
        /// Debit note (`383`).
        DebitNote = 3,
    }

    /// Standard (B2B, cleared) or simplified (B2C, reported) invoice.
    ///
    /// Discriminants match the `u8` codes used before 0.6.
    #[diplomat::enum_convert(inv_core::InvoiceSubType)]
    #[derive(Debug, PartialEq, Eq)]
    pub enum InvoiceSubType {
        Standard = 0,
        Simplified = 1,
    }

    /// Whether a document-level adjustment is an allowance (discount) or a charge.
    #[diplomat::enum_convert(inv_core::AdjustmentKind)]
    #[derive(Debug, PartialEq, Eq)]
    pub enum AdjustmentKind {
        Allowance = 0,
        Charge = 1,
    }

    /// Named bits of the `u8` invoice flag mask accepted by
    /// `InvoiceBuilder::set_flags` and returned by `InvoiceData::flags`.
    ///
    /// Each discriminant is the flag's bit value; `bit()` returns it as a `u8`
    /// for languages whose enums do not expose their discriminant.
    #[derive(Debug, PartialEq, Eq)]
    pub enum InvoiceFlag {
        ThirdParty = 1,
        Nominal = 2,
        Export = 4,
        Summary = 8,
        SelfBilled = 16,
    }

    impl InvoiceFlag {
        /// The flag's bit within the invoice flag mask.
        pub fn bit(self) -> u8 {
            self as u8
        }
    }

    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct Address(pub(crate) inv_core::Address);
    impl Address {
        /// The exact value as JSON, for a binding that keeps no native object.
        #[diplomat::attr(not(dart), disable)]
        pub fn to_json(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write_json(&self.0, out))
        }
        /// Restore a value from its own `to_json`. Not for other JSON: nothing is checked.
        #[diplomat::attr(not(dart), disable)]
        pub fn from_json(json: &DiplomatStr) -> Result<Box<Address>, Box<BindingError>> {
            boundary(|| Ok(Box::new(Self(read_json(json)?))))
        }
        pub fn with_province(
            &self,
            value: &DiplomatStr,
        ) -> Result<Box<Address>, Box<BindingError>> {
            boundary(|| {
                Ok(Box::new(Address(
                    self.0.clone().with_province(text(value)?),
                )))
            })
        }
        pub fn province(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.province(), out)
        }

        #[allow(clippy::too_many_arguments)]
        pub fn new(
            country_code: &DiplomatStr,
            city: &DiplomatStr,
            street: &DiplomatStr,
            building_number: &DiplomatStr,
            postal_code: &DiplomatStr,
            additional_street: Option<&DiplomatStr>,
            additional_number: Option<&DiplomatStr>,
            district: Option<&DiplomatStr>,
        ) -> Result<Box<Address>, Box<BindingError>> {
            boundary(|| {
                let mut address = inv_core::Address::new(
                    inv_core::CountryCode::parse(text(country_code)?).map_err(core_error)?,
                    text(city)?,
                    text(street)?,
                    text(building_number)?,
                    text(postal_code)?,
                );
                if let Some(value) = optional_text(additional_street)? {
                    address = address.with_additional_street(value);
                }
                if let Some(value) = optional_text(additional_number)? {
                    address = address.with_additional_number(value);
                }
                if let Some(value) = optional_text(district)? {
                    address = address.with_district(value);
                }
                Ok(Box::new(Address(address)))
            })
        }
        pub fn city(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.city(), out))
        }
        pub fn street(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.street(), out))
        }
        pub fn building_number(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.building_number(), out))
        }
        pub fn postal_code(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.postal_code(), out))
        }
        pub fn country_code(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.country_code().as_str(), out))
        }
        pub fn additional_street(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.additional_street(), out)
        }
        pub fn additional_number(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.additional_number(), out)
        }
        pub fn district(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.district(), out)
        }
    }
    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct VatId(pub(crate) inv_core::VatId);
    impl VatId {
        pub fn value(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.as_str(), out))
        }
    }
    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct OtherId(pub(crate) inv_core::OtherId);
    impl OtherId {
        pub fn value(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.as_str(), out))
        }
        pub fn scheme(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.scheme_id(), out)
        }
    }
    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct InvoiceNote(pub(crate) inv_core::InvoiceNote);
    impl InvoiceNote {
        pub fn language_id(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.language_id(), out)
        }

        pub fn language(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.language(), out))
        }
        pub fn text(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.text(), out))
        }
    }
    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct OriginalInvoiceRef(pub(crate) inv_core::OriginalInvoiceRef);
    impl OriginalInvoiceRef {
        /// The exact value as JSON, for a binding that keeps no native object.
        #[diplomat::attr(not(any(dart, dotnet, kotlin)), disable)]
        pub fn to_json(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write_json(&self.0, out))
        }
        /// Restore a value from its own `to_json`. Not for other JSON: nothing is checked.
        #[diplomat::attr(not(any(dart, dotnet, kotlin)), disable)]
        pub fn from_json(json: &DiplomatStr) -> Result<Box<OriginalInvoiceRef>, Box<BindingError>> {
            boundary(|| Ok(Box::new(Self(read_json(json)?))))
        }
        pub fn new(
            id: &DiplomatStr,
            uuid: Option<&DiplomatStr>,
            date: Option<&DiplomatStr>,
            time: Option<&DiplomatStr>,
            type_code: Option<&DiplomatStr>,
        ) -> Result<Box<OriginalInvoiceRef>, Box<BindingError>> {
            boundary(|| {
                let mut r = inv_core::OriginalInvoiceRef::new(text(id)?);
                if let Some(v) = optional_text(uuid)? {
                    r = r.with_uuid(inv_core::InvoiceUuid::parse(v).map_err(core_error)?);
                }
                if let Some(v) = optional_text(date)? {
                    r = r.with_issue_date(inv_core::InvoiceDate::parse(v).map_err(core_error)?);
                }
                if let Some(v) = optional_text(time)? {
                    r = r.with_issue_time(inv_core::InvoiceTime::parse(v).map_err(core_error)?);
                }
                if let Some(v) = optional_text(type_code)? {
                    r = r.with_document_type_code(v);
                }
                Ok(Box::new(Self(r)))
            })
        }
        pub fn issue_time(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.issue_time().map(|v| v.as_str()), out)
        }
        pub fn document_type_code(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.document_type_code(), out)
        }

        pub fn id(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.id(), out))
        }
        pub fn uuid(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.uuid(), out)
        }
        pub fn issue_date(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.issue_date().map(|v| v.as_str()), out)
        }
    }
    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct Party(pub(super) PartyData);
    impl Party {
        pub fn identifiers_len(&self) -> usize {
            self.0.identifiers.len()
        }
        pub fn identifier(&self, index: usize) -> Result<Box<OtherId>, Box<BindingError>> {
            boundary(|| {
                self.0
                    .identifiers
                    .get(index)
                    .cloned()
                    .map(|v| Box::new(OtherId(v)))
                    .ok_or_else(|| local_error(1, "identifier index out of range"))
            })
        }

        pub fn address(&self) -> Result<Option<Box<Address>>, Box<BindingError>> {
            boundary(|| Ok(self.0.address.clone().map(|a| Box::new(Address(a)))))
        }
        pub fn vat_id(&self) -> Result<Option<Box<VatId>>, Box<BindingError>> {
            boundary(|| Ok(self.0.vat_id.clone().map(|v| Box::new(VatId(v)))))
        }
        pub fn other_id(&self) -> Result<Option<Box<OtherId>>, Box<BindingError>> {
            boundary(|| {
                Ok(self
                    .0
                    .identifiers
                    .first()
                    .cloned()
                    .map(|v| Box::new(OtherId(v))))
            })
        }
        pub fn name(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.name.as_str(), out))
        }
    }
    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct TaxExemption(pub(crate) inv_core::TaxExemption);
    impl TaxExemption {
        /// The exact value as JSON, for a binding that keeps no native object.
        #[diplomat::attr(not(any(dart, dotnet, kotlin)), disable)]
        pub fn to_json(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write_json(&self.0, out))
        }
        /// Restore a value from its own `to_json`. Not for other JSON: nothing is checked.
        #[diplomat::attr(not(any(dart, dotnet, kotlin)), disable)]
        pub fn from_json(json: &DiplomatStr) -> Result<Box<TaxExemption>, Box<BindingError>> {
            boundary(|| Ok(Box::new(Self(read_json(json)?))))
        }
        pub fn new(
            code: Option<&DiplomatStr>,
            reason: Option<&DiplomatStr>,
        ) -> Result<Box<TaxExemption>, Box<BindingError>> {
            boundary(|| {
                let mut exemption = inv_core::TaxExemption::default();
                if let Some(value) = optional_text(code)? {
                    exemption = exemption.with_reason_code(value);
                }
                if let Some(value) = optional_text(reason)? {
                    exemption = exemption.with_reason(value);
                }
                Ok(Box::new(Self(exemption)))
            })
        }
        pub fn reason_code(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.reason_code(), out)
        }
        pub fn reason(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.reason(), out)
        }
    }
    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct AllowanceCharge(pub(crate) inv_core::AllowanceCharge);
    impl AllowanceCharge {
        /// The exact value as JSON, for a binding that keeps no native object.
        #[diplomat::attr(not(any(dart, dotnet, kotlin)), disable)]
        pub fn to_json(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write_json(&self.0, out))
        }
        /// Restore a value from its own `to_json`. Not for other JSON: nothing is checked.
        #[diplomat::attr(not(any(dart, dotnet, kotlin)), disable)]
        pub fn from_json(json: &DiplomatStr) -> Result<Box<AllowanceCharge>, Box<BindingError>> {
            boundary(|| Ok(Box::new(Self(read_json(json)?))))
        }
        pub fn has_vat_rate(&self) -> bool {
            self.0.has_vat_rate()
        }

        pub fn omit_vat_rate(&self) -> Result<Box<AllowanceCharge>, Box<BindingError>> {
            boundary(|| {
                if self.0.category() != inv_core::VatCategory::OutOfScope
                    || self.0.rate() != fatoora_core::Decimal::ZERO
                {
                    return Err(local_error(
                        1,
                        "only out-of-scope adjustments can omit a zero VAT rate",
                    ));
                }
                Ok(Box::new(Self(self.0.clone().omit_vat_rate())))
            })
        }

        /// Retain this adjustment's metadata and check its percentage calculation.
        pub fn with_percentage(
            &self,
            base: &DiplomatStr,
            percent: &DiplomatStr,
        ) -> Result<Box<AllowanceCharge>, Box<BindingError>> {
            boundary(|| {
                let base = decimal(base, "base")?;
                let percent = decimal(percent, "percent")?;
                inv_core::Adjustment::percent_of(base, percent)
                    .supplied_amount(self.0.amount())
                    .document_value(self.0.kind())
                    .map_err(core_error)?;
                Ok(Box::new(Self(
                    self.0
                        .clone()
                        .with_base_amount(base)
                        .with_percentage(percent),
                )))
            })
        }

        pub fn base_amount(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.base_amount().map(|v| v.to_string()), out)
        }
        pub fn percentage(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.percentage().map(|v| v.to_string()), out)
        }

        #[allow(clippy::too_many_arguments)]
        pub fn new(
            kind: AdjustmentKind,
            amount: &DiplomatStr,
            reason: Option<&DiplomatStr>,
            reason_code: Option<&DiplomatStr>,
            category: VatCategory,
            rate: &DiplomatStr,
            exemption: &TaxExemption,
        ) -> Result<Box<AllowanceCharge>, Box<BindingError>> {
            boundary(|| {
                // Parse in the original field order so the first reported error is unchanged.
                let amount = decimal(amount, "amount")?;
                let reason = optional_text(reason)?;
                let reason_code = optional_text(reason_code)?;
                let mut entry = inv_core::AllowanceCharge::new(
                    kind.into(),
                    amount,
                    category.into(),
                    decimal(rate, "rate")?,
                )
                .with_exemption(exemption.0.clone());
                if let Some(value) = reason {
                    entry = entry.with_reason(value);
                }
                if let Some(value) = reason_code {
                    entry = entry.with_reason_code(value);
                }
                Ok(Box::new(Self(entry)))
            })
        }
        pub fn kind(&self) -> AdjustmentKind {
            self.0.kind().into()
        }
        pub fn amount(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.amount().to_string(), out))
        }
        pub fn rate(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.rate().to_string(), out))
        }
        pub fn category(&self) -> VatCategory {
            self.0.category().into()
        }
        /// Return an independent adjustment with the given number of identical tax classifications.
        pub fn with_tax_category_count(
            &self,
            count: usize,
        ) -> Result<Box<AllowanceCharge>, Box<BindingError>> {
            boundary(|| {
                if !(1..=inv_core::AllowanceCharge::MAX_TAX_CATEGORY_COUNT).contains(&count) {
                    return Err(local_error(
                        1,
                        "tax category count must be between 1 and 1024",
                    ));
                }
                Ok(Box::new(Self(
                    self.0.clone().with_tax_category_count(count),
                )))
            })
        }

        pub fn tax_category_count(&self) -> usize {
            self.0.tax_category_count()
        }
        pub fn reason(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.reason(), out)
        }
        pub fn reason_code(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.reason_code(), out)
        }
        pub fn exemption(&self) -> Result<Box<TaxExemption>, Box<BindingError>> {
            boundary(|| Ok(Box::new(TaxExemption(self.0.exemption().clone()))))
        }
    }
    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct VatBreakdown(pub(crate) inv_core::VatBreakdown);
    impl VatBreakdown {
        /// The exact value as JSON, for a binding that keeps no native object.
        #[diplomat::attr(not(any(dart, dotnet, kotlin)), disable)]
        pub fn to_json(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write_json(&self.0, out))
        }
        /// Restore a value from its own `to_json`. Not for other JSON: nothing is checked.
        #[diplomat::attr(not(any(dart, dotnet, kotlin)), disable)]
        pub fn from_json(json: &DiplomatStr) -> Result<Box<VatBreakdown>, Box<BindingError>> {
            boundary(|| Ok(Box::new(Self(read_json(json)?))))
        }
        pub fn has_vat_rate(&self) -> bool {
            self.0.has_vat_rate()
        }
        pub fn omit_vat_rate(&self) -> Result<Box<VatBreakdown>, Box<BindingError>> {
            boundary(|| {
                Ok(Box::new(Self(
                    self.0.clone().omit_vat_rate().map_err(core_error)?,
                )))
            })
        }
        pub fn new(
            category: VatCategory,
            rate: &DiplomatStr,
            taxable_amount: &DiplomatStr,
            tax_amount: &DiplomatStr,
            exemption: &TaxExemption,
        ) -> Result<Box<VatBreakdown>, Box<BindingError>> {
            boundary(|| {
                Ok(Box::new(Self(
                    inv_core::VatBreakdown::new(
                        category.into(),
                        decimal(rate, "rate")?,
                        decimal(taxable_amount, "taxable_amount")?,
                        decimal(tax_amount, "tax_amount")?,
                    )
                    .map_err(core_error)?
                    .with_exemption(exemption.0.clone()),
                )))
            })
        }

        pub fn category(&self) -> VatCategory {
            self.0.category().into()
        }
        pub fn rate(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.rate().to_string(), out))
        }
        pub fn taxable_amount(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.taxable_amount().to_string(), out))
        }
        pub fn tax_amount(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.tax_amount().to_string(), out))
        }
        pub fn exemption(&self) -> Result<Box<TaxExemption>, Box<BindingError>> {
            boundary(|| Ok(Box::new(TaxExemption(self.0.exemption().clone()))))
        }
    }
    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct Adjustment(pub(crate) inv_core::Adjustment);
    impl Adjustment {
        /// The exact value as JSON, for a binding that keeps no native object.
        #[diplomat::attr(not(any(dart, dotnet, kotlin)), disable)]
        pub fn to_json(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write_json(&self.0, out))
        }
        /// Restore a value from its own `to_json`. Not for other JSON: nothing is checked.
        #[diplomat::attr(not(any(dart, dotnet, kotlin)), disable)]
        pub fn from_json(json: &DiplomatStr) -> Result<Box<Adjustment>, Box<BindingError>> {
            boundary(|| Ok(Box::new(Self(read_json(json)?))))
        }
        pub fn amount(value: &DiplomatStr) -> Result<Box<Adjustment>, Box<BindingError>> {
            boundary(|| {
                Ok(Box::new(Self(inv_core::Adjustment::amount(decimal(
                    value, "amount",
                )?))))
            })
        }
        /// Create an adjustment of `percent` percent of `base`.
        pub fn percent_of(
            base: &DiplomatStr,
            percent: &DiplomatStr,
        ) -> Result<Box<Adjustment>, Box<BindingError>> {
            boundary(|| {
                Ok(Box::new(Self(inv_core::Adjustment::percent_of(
                    decimal(base, "base")?,
                    decimal(percent, "percent")?,
                ))))
            })
        }
        /// Return a copy with an explicit amount, checked against the percentage calculation.
        pub fn supplied_amount(
            &self,
            value: &DiplomatStr,
        ) -> Result<Box<Adjustment>, Box<BindingError>> {
            boundary(|| {
                Ok(Box::new(Self(
                    self.0.clone().supplied_amount(decimal(value, "amount")?),
                )))
            })
        }
        pub fn with_reason(
            &self,
            reason: Option<&DiplomatStr>,
            code: Option<&DiplomatStr>,
        ) -> Result<Box<Adjustment>, Box<BindingError>> {
            boundary(|| {
                let mut a = self.0.clone();
                if let Some(v) = reason {
                    a = a.with_reason(text(v)?);
                }
                if let Some(v) = code {
                    a = a.with_reason_code(text(v)?);
                }
                Ok(Box::new(Self(a)))
            })
        }
        pub fn value(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.value().map_err(core_error)?.to_string(), out))
        }
        pub fn base_amount(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.base_amount().map(|v| v.to_string()), out)
        }
        pub fn percentage(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.percentage().map(|v| v.to_string()), out)
        }
        pub fn reason(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.reason(), out)
        }
        pub fn reason_code(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.reason_code(), out)
        }
    }
    #[diplomat::opaque_mut]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct LineItemBuilder(pub(crate) Option<inv_core::LineItemBuilder>);
    impl LineItemBuilder {
        pub fn set_tax_total_present(&mut self, present: bool) -> Result<(), Box<BindingError>> {
            boundary(|| self.update(|b| b.tax_total_present(present)))
        }
        pub fn set_gross_amount_present(&mut self, present: bool) -> Result<(), Box<BindingError>> {
            boundary(|| self.update(|b| b.gross_amount_present(present)))
        }
        pub fn new() -> Box<LineItemBuilder> {
            Box::new(Self(Some(inv_core::LineItem::builder())))
        }
        pub fn build(&mut self) -> Result<Box<InvoiceLineItem>, Box<BindingError>> {
            boundary(|| {
                let b = self
                    .0
                    .take()
                    .ok_or_else(|| local_error(1, "line builder consumed"))?;
                Ok(Box::new(InvoiceLineItem(b.build().map_err(core_error)?)))
            })
        }
        pub fn set_item_name(&mut self, value: &DiplomatStr) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let value = text(value)?;
                self.update(|b| b.item_name(value))
            })
        }
        pub fn set_invoiced_quantity_unit_code(
            &mut self,
            value: &DiplomatStr,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let value = text(value)?;
                self.update(|b| b.invoiced_quantity_unit_code(value))
            })
        }
        pub fn set_item_price_base_quantity_unit_code(
            &mut self,
            value: &DiplomatStr,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let value = text(value)?;
                self.update(|b| b.item_price_base_quantity_unit_code(value))
            })
        }
        pub fn set_id(&mut self, value: &DiplomatStr) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let value = text(value)?;
                self.update(|b| b.id(value))
            })
        }
        pub fn set_invoiced_quantity(
            &mut self,
            value: &DiplomatStr,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let value = decimal(value, "invoiced_quantity")?;
                self.update(|b| b.invoiced_quantity(value))
            })
        }
        pub fn set_item_net_price(&mut self, value: &DiplomatStr) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let value = decimal(value, "item_net_price")?;
                self.update(|b| b.item_net_price(value))
            })
        }
        pub fn set_item_gross_price(
            &mut self,
            value: &DiplomatStr,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let value = decimal(value, "item_gross_price")?;
                self.update(|b| b.item_gross_price(value))
            })
        }
        pub fn set_item_price_discount(
            &mut self,
            value: &DiplomatStr,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let value = decimal(value, "item_price_discount")?;
                self.update(|b| b.item_price_discount(value))
            })
        }
        pub fn set_item_price_base_quantity(
            &mut self,
            value: &DiplomatStr,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let value = decimal(value, "item_price_base_quantity")?;
                self.update(|b| b.item_price_base_quantity(value))
            })
        }
        pub fn set_line_net_amount(
            &mut self,
            value: &DiplomatStr,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let value = decimal(value, "line_net_amount")?;
                self.update(|b| b.line_net_amount(value))
            })
        }
        pub fn set_line_vat_amount(
            &mut self,
            value: &DiplomatStr,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let value = decimal(value, "line_vat_amount")?;
                self.update(|b| b.line_vat_amount(value))
            })
        }
        pub fn set_line_amount_with_vat(
            &mut self,
            value: &DiplomatStr,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let value = decimal(value, "line_amount_with_vat")?;
                self.update(|b| b.line_amount_with_vat(value))
            })
        }
        pub fn set_vat_rate(&mut self, value: &DiplomatStr) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let value = decimal(value, "vat_rate")?;
                self.update(|b| b.vat_rate(value))
            })
        }
        pub fn set_vat_category(&mut self, value: VatCategory) -> Result<(), Box<BindingError>> {
            boundary(|| self.update(|b| b.vat_category(value.into())))
        }
        pub fn set_exemption(&mut self, value: &TaxExemption) -> Result<(), Box<BindingError>> {
            boundary(|| self.update(|b| b.exemption(value.0.clone())))
        }
        pub fn add_allowance(&mut self, value: &Adjustment) -> Result<(), Box<BindingError>> {
            boundary(|| self.update(|b| b.allowance(value.0.clone())))
        }
        pub fn add_charge(&mut self, value: &Adjustment) -> Result<(), Box<BindingError>> {
            boundary(|| self.update(|b| b.charge(value.0.clone())))
        }
        pub fn add_document_reference(
            &mut self,
            value: &OriginalInvoiceRef,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| self.update(|b| b.document_reference(value.0.clone())))
        }
        pub fn add_tax_subtotal(&mut self, value: &VatBreakdown) -> Result<(), Box<BindingError>> {
            boundary(|| self.update(|b| b.tax_subtotal(value.0.clone())))
        }
        pub fn set_item_seller_identifier(
            &mut self,
            value: &DiplomatStr,
            scheme: Option<&DiplomatStr>,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let value = InvoiceBuilder::other(Some(value), scheme)?
                    .ok_or_else(|| local_error(1, "identifier required"))?;
                self.update(|b| b.item_seller_identifier(value))
            })
        }
        pub fn set_item_buyer_identifier(
            &mut self,
            value: &DiplomatStr,
            scheme: Option<&DiplomatStr>,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let value = InvoiceBuilder::other(Some(value), scheme)?
                    .ok_or_else(|| local_error(1, "identifier required"))?;
                self.update(|b| b.item_buyer_identifier(value))
            })
        }
        pub fn set_item_standard_identifier(
            &mut self,
            value: &DiplomatStr,
            scheme: Option<&DiplomatStr>,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let value = InvoiceBuilder::other(Some(value), scheme)?
                    .ok_or_else(|| local_error(1, "identifier required"))?;
                self.update(|b| b.item_standard_identifier(value))
            })
        }
    }
    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct PaymentMeans(pub(crate) inv_core::PaymentMeans);
    impl PaymentMeans {
        /// The exact value as JSON, for a binding that keeps no native object.
        #[diplomat::attr(not(any(dart, dotnet, kotlin)), disable)]
        pub fn to_json(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write_json(&self.0, out))
        }
        /// Restore a value from its own `to_json`. Not for other JSON: nothing is checked.
        #[diplomat::attr(not(any(dart, dotnet, kotlin)), disable)]
        pub fn from_json(json: &DiplomatStr) -> Result<Box<PaymentMeans>, Box<BindingError>> {
            boundary(|| Ok(Box::new(Self(read_json(json)?))))
        }
        pub fn with_instruction_note(
            &self,
            value: &DiplomatStr,
        ) -> Result<Box<PaymentMeans>, Box<BindingError>> {
            boundary(|| {
                Ok(Box::new(Self(
                    self.0.clone().with_instruction_note(text(value)?),
                )))
            })
        }
        pub fn instruction_notes_len(&self) -> usize {
            self.0.instruction_notes().len()
        }
        pub fn instruction_note_at(
            &self,
            index: usize,
            out: &mut DiplomatWrite,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let note = self
                    .0
                    .instruction_notes()
                    .get(index)
                    .ok_or_else(|| local_error(1, "instruction index out of range"))?;
                write(note, out)
            })
        }

        pub fn new(
            code: &DiplomatStr,
            instruction: Option<&DiplomatStr>,
        ) -> Result<Box<PaymentMeans>, Box<BindingError>> {
            boundary(|| {
                let mut p = inv_core::PaymentMeans::new(text(code)?);
                if let Some(note) = optional_text(instruction)? {
                    p = p.with_instruction_note(note);
                }
                Ok(Box::new(Self(p)))
            })
        }
        pub fn with_account(
            &self,
            id: Option<&DiplomatStr>,
            terms: Option<&DiplomatStr>,
        ) -> Result<Box<PaymentMeans>, Box<BindingError>> {
            boundary(|| {
                let mut account = inv_core::PaymentAccount::default();
                if let Some(value) = optional_text(id)? {
                    account = account.with_payment_account_identifier(value);
                }
                if let Some(value) = optional_text(terms)? {
                    account = account.with_payment_terms(value);
                }
                Ok(Box::new(Self(
                    self.0.clone().with_payee_financial_account(account),
                )))
            })
        }
        pub fn code(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.code(), out))
        }
        pub fn instruction_note(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.instruction_notes().first(), out)
        }
        pub fn has_account(&self) -> bool {
            self.0.payee_financial_account().is_some()
        }
        pub fn account_identifier(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(
                self.0
                    .payee_financial_account()
                    .as_ref()
                    .and_then(|v| v.payment_account_identifier()),
                out,
            )
        }
        pub fn payment_terms(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(
                self.0
                    .payee_financial_account()
                    .as_ref()
                    .and_then(|v| v.payment_terms()),
                out,
            )
        }
    }
    /// The invoice counter and previous invoice hash that an invoice must have.
    ///
    /// Each device numbers its invoices from 1 and puts the hash of the invoice before
    /// into every new one. All its documents share this chain, credit and debit notes
    /// too, and a rejected document keeps its place.
    ///
    /// Nothing is stored here: save the counter and hash of each invoice you issue,
    /// and lock them while you issue the next one.
    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct ChainPosition(inv_core::ChainPosition);
    impl ChainPosition {
        /// The position of a device's first invoice: counter 1 and the fixed initial hash.
        pub fn first() -> Box<ChainPosition> {
            Box::new(Self(inv_core::ChainPosition::first()))
        }
        /// The position after the invoice with this counter and hash.
        ///
        /// Pass the last invoice the device issued, even if it was rejected. Fails if
        /// the counter is zero or has no successor, or if the hash is not the Base64 of
        /// a 32-byte SHA-256 digest.
        pub fn after(
            previous_counter: u64,
            previous_hash: &DiplomatStr,
        ) -> Result<Box<ChainPosition>, Box<BindingError>> {
            boundary(|| {
                let hash =
                    inv_core::InvoiceHash::parse(text(previous_hash)?).map_err(core_error)?;
                Ok(Box::new(Self(
                    inv_core::ChainPosition::after(previous_counter, hash).map_err(core_error)?,
                )))
            })
        }
        /// The position after a signed invoice.
        ///
        /// Fails if its counter is zero or has no successor.
        pub fn after_invoice(
            previous: &SignedInvoice,
        ) -> Result<Box<ChainPosition>, Box<BindingError>> {
            boundary(|| {
                Ok(Box::new(Self(
                    inv_core::ChainPosition::after_invoice(previous.get()?).map_err(core_error)?,
                )))
            })
        }
        /// The invoice counter value (ICV) of the invoice at this position.
        pub fn invoice_counter(&self) -> u64 {
            self.0.invoice_counter()
        }
        /// The previous invoice hash (PIH) of the invoice at this position.
        pub fn previous_invoice_hash(
            &self,
            out: &mut DiplomatWrite,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.previous_invoice_hash(), out))
        }
    }
    #[diplomat::opaque_mut]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct InvoiceBuilder(
        pub(crate) Option<inv_core::InvoiceBuilder>,
        pub(crate) super::PartiesSet,
    );
    impl InvoiceBuilder {
        /// Add another identifier to the seller that is set.
        ///
        /// It belongs to that seller: setting the seller again replaces it too.
        /// Fails if no seller is set yet.
        pub fn add_seller_identifier(
            &mut self,
            value: &DiplomatStr,
            scheme: Option<&DiplomatStr>,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let value = Self::other(Some(value), scheme)?.unwrap();
                if !self.1.seller {
                    return Err(local_error(
                        1,
                        "set the seller before adding an identifier to it",
                    ));
                }
                #[allow(deprecated)] // The flat setters of the bridge have no party value.
                self.update(|b| b.seller_identifier(value))
            })
        }
        /// Add another identifier to the buyer that is set.
        ///
        /// It belongs to that buyer: setting the buyer again replaces it too.
        /// Fails if no buyer is set yet.
        pub fn add_buyer_identifier(
            &mut self,
            value: &DiplomatStr,
            scheme: Option<&DiplomatStr>,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let value = Self::other(Some(value), scheme)?.unwrap();
                if !self.1.buyer {
                    return Err(local_error(
                        1,
                        "set the buyer before adding an identifier to it",
                    ));
                }
                #[allow(deprecated)] // The flat setters of the bridge have no party value.
                self.update(|b| b.buyer_identifier(value))
            })
        }

        pub fn add_vat_breakdown(&mut self, value: &VatBreakdown) -> Result<(), Box<BindingError>> {
            boundary(|| self.update(|b| b.vat_breakdown(value.0.clone())))
        }

        pub fn add_payment_means(&mut self, value: &PaymentMeans) -> Result<(), Box<BindingError>> {
            boundary(|| self.update(|b| b.payment_means(value.0.clone())))
        }
        pub fn add_note(
            &mut self,
            language: Option<&DiplomatStr>,
            value: &DiplomatStr,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let value = text(value)?;
                let note = match language {
                    Some(v) => inv_core::InvoiceNote::new(text(v)?, value),
                    None => inv_core::InvoiceNote::without_language(value),
                };
                self.update(|b| b.note(note))
            })
        }
        /// Append a document-level allowance (discount), mirroring core `InvoiceBuilder::allowance`.
        pub fn add_allowance(
            &mut self,
            value: &Adjustment,
            category: VatCategory,
            rate: &DiplomatStr,
            exemption: &TaxExemption,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let kind = inv_core::AdjustmentKind::Allowance;
                let value = Self::document_adjustment(kind, value, category, rate, exemption)?;
                self.update(|b| b.allowance(value))
            })
        }
        /// Append a document-level charge, mirroring core `InvoiceBuilder::charge`.
        pub fn add_charge(
            &mut self,
            value: &Adjustment,
            category: VatCategory,
            rate: &DiplomatStr,
            exemption: &TaxExemption,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let kind = inv_core::AdjustmentKind::Charge;
                let value = Self::document_adjustment(kind, value, category, rate, exemption)?;
                self.update(|b| b.charge(value))
            })
        }
        pub fn set_buyer_without_address(
            &mut self,
            name: &DiplomatStr,
            vat_id: Option<&DiplomatStr>,
            other_id: Option<&DiplomatStr>,
            scheme: Option<&DiplomatStr>,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let name = text(name)?;
                let vat_id = optional_text(vat_id)?;
                let other = Self::other(other_id, scheme)?;
                let vat_id = vat_id
                    .map(inv_core::VatId::parse)
                    .transpose()
                    .map_err(core_error)?;
                let buyer = inv_core::Buyer::new(name, None, vat_id, other);
                self.update(|b| b.buyer(buyer))?;
                self.1.buyer = true;
                Ok(())
            })
        }

        /// Construct a credit or debit note with a complete billing reference.
        pub fn new_with_reference(
            kind: InvoiceTypeKind,
            subtype: InvoiceSubType,
            reference: &OriginalInvoiceRef,
            reason: &DiplomatStr,
        ) -> Result<Box<InvoiceBuilder>, Box<BindingError>> {
            boundary(|| {
                let sub = subtype.into();
                let reason = text(reason)?.to_owned();
                let invoice_type = match kind {
                    InvoiceTypeKind::CreditNote => inv_core::InvoiceType::CreditNote(sub),
                    InvoiceTypeKind::DebitNote => inv_core::InvoiceType::DebitNote(sub),
                    InvoiceTypeKind::Tax | InvoiceTypeKind::Prepayment => {
                        return Err(local_error(
                            1,
                            "billing references require a credit or debit note",
                        ));
                    }
                };
                Ok(Box::new(Self(
                    Some(
                        inv_core::InvoiceBuilder::new(invoice_type)
                            .billing_reference(reference.0.clone())
                            .payment_instruction(reason),
                    ),
                    Default::default(),
                )))
            })
        }

        /// Sets the reason for a credit or debit note: the first note of every payment means,
        /// as ZATCA wants a note on each one (BR-KSA-17). In other invoices it only goes on the
        /// first payment means. The payment means can be added before or after this call, and
        /// their own notes follow. If a payment means already starts with the same text, it is
        /// not repeated there. Replaces the note of an earlier call and the reason given to the
        /// constructor, but no note of a payment means.
        pub fn set_payment_instruction(
            &mut self,
            instruction: &DiplomatStr,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let instruction = text(instruction)?;
                self.update(|b| b.payment_instruction(instruction))
            })
        }
        /// Sets the prepaid amount, which reduces the amount to pay. Not needed with prepayment
        /// lines: building adds up what they state. An amount that is set, also zero, must be
        /// equal to that sum.
        pub fn set_prepaid_amount(
            &mut self,
            amount: &DiplomatStr,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let amount = decimal(amount, "prepaid_amount")?;
                self.update(|b| b.prepaid_amount(amount))
            })
        }
        pub fn set_payable_rounding_amount(
            &mut self,
            amount: &DiplomatStr,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let amount = decimal(amount, "payable_rounding_amount")?;
                self.update(|b| b.payable_rounding_amount(amount))
            })
        }

        pub fn set_delivery(
            &mut self,
            actual: Option<&DiplomatStr>,
            latest: Option<&DiplomatStr>,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let actual_date = optional_text(actual)?
                    .map(inv_core::InvoiceDate::parse)
                    .transpose()
                    .map_err(core_error)?;
                let latest_date = optional_text(latest)?
                    .map(inv_core::InvoiceDate::parse)
                    .transpose()
                    .map_err(core_error)?;
                self.update(|b| {
                    let mut delivery = inv_core::Delivery::default();
                    if let Some(date) = actual_date {
                        delivery = delivery.with_actual_date(date);
                    }
                    if let Some(date) = latest_date {
                        delivery = delivery.with_latest_date(date);
                    }
                    b.delivery(delivery)
                })
            })
        }
        pub fn set_tax_currency(
            &mut self,
            currency: &DiplomatStr,
            amount: &DiplomatStr,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let currency =
                    inv_core::CurrencyCode::parse(text(currency)?).map_err(core_error)?;
                let amount = decimal(amount, "amount")?;
                self.update(|b| b.tax_currency(currency, amount))
            })
        }
        pub fn add_tax_exemption(
            &mut self,
            category: VatCategory,
            rate: &DiplomatStr,
            exemption: &TaxExemption,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let category = category.into();
                let rate = decimal(rate, "rate")?;
                self.update(|b| b.tax_exemption(category, rate, exemption.0.clone()))
            })
        }
        pub fn add_adjustment(
            &mut self,
            adjustment: &AllowanceCharge,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| self.update(|b| b.adjustment(adjustment.0.clone())))
        }
        pub fn add_item(&mut self, item: &InvoiceLineItem) -> Result<(), Box<BindingError>> {
            boundary(|| self.update(|b| b.line_item(item.0.clone())))
        }

        pub fn new(
            kind: InvoiceTypeKind,
            subtype: InvoiceSubType,
            original_id: Option<&DiplomatStr>,
            original_uuid: Option<&DiplomatStr>,
            original_date: Option<&DiplomatStr>,
            reason: Option<&DiplomatStr>,
        ) -> Result<Box<InvoiceBuilder>, Box<BindingError>> {
            boundary(|| {
                let sub = subtype.into();
                let mut billing = None;
                let mut instruction = None;
                let kind = match kind {
                    InvoiceTypeKind::Tax => inv_core::InvoiceType::Tax(sub),
                    InvoiceTypeKind::Prepayment => inv_core::InvoiceType::Prepayment(sub),
                    InvoiceTypeKind::CreditNote | InvoiceTypeKind::DebitNote => {
                        if let Some(id) = original_id {
                            let mut original = inv_core::OriginalInvoiceRef::new(text(id)?);
                            if let Some(v) = original_uuid {
                                original = original.with_uuid(
                                    inv_core::InvoiceUuid::parse(text(v)?).map_err(core_error)?,
                                );
                            }
                            if let Some(v) = original_date {
                                original = original.with_issue_date(
                                    inv_core::InvoiceDate::parse(text(v)?).map_err(core_error)?,
                                );
                            }
                            billing = Some(original);
                        } else if original_uuid.is_some() || original_date.is_some() {
                            return Err(local_error(
                                1,
                                "reference metadata requires an original invoice id",
                            ));
                        }
                        instruction = optional_text(reason)?;
                        if kind == InvoiceTypeKind::CreditNote {
                            inv_core::InvoiceType::CreditNote(sub)
                        } else {
                            inv_core::InvoiceType::DebitNote(sub)
                        }
                    }
                };
                let mut builder = inv_core::InvoiceBuilder::new(kind);
                if let Some(reference) = billing {
                    builder = builder.billing_reference(reference);
                }
                if let Some(reason) = instruction {
                    builder = builder.payment_instruction(reason);
                }
                Ok(Box::new(InvoiceBuilder(Some(builder), Default::default())))
            })
        }
        pub fn add_billing_reference(
            &mut self,
            value: &OriginalInvoiceRef,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| self.update(|b| b.billing_reference(value.0.clone())))
        }
        pub fn set_purchase_order_id(
            &mut self,
            value: &DiplomatStr,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let value = text(value)?;
                self.update(|b| b.purchase_order_id(value))
            })
        }
        pub fn set_contract_id(&mut self, value: &DiplomatStr) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let value = text(value)?;
                self.update(|b| b.contract_id(value))
            })
        }
        pub fn set_id(&mut self, value: &DiplomatStr) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let value = text(value)?;
                self.update(|b| b.id(value))
            })
        }
        pub fn set_uuid(&mut self, value: &DiplomatStr) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let value = inv_core::InvoiceUuid::parse(text(value)?).map_err(core_error)?;
                self.update(|b| b.uuid(value))
            })
        }
        /// Sets the issue time: `YYYY-MM-DDTHH:MM:SS` in Riyadh time, or with a final `Z` in
        /// UTC. The invoice states the same clock. Between 00:00 and 03:00 in Riyadh, the UTC
        /// date is the day before, which can be in another tax period. Riyadh time can also end
        /// with `+03:00`; another offset is an error.
        pub fn set_issue_datetime(&mut self, value: &DiplomatStr) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let value = inv_core::IssueTimestamp::parse(text(value)?).map_err(core_error)?;
                self.update(|b| b.issue_datetime(value))
            })
        }
        /// `set_issue_datetime` for a time type of the language, as RFC 3339 text with any
        /// offset and fraction. The invoice states it in Riyadh time and whole seconds: a
        /// fraction of a second is dropped, not rounded.
        #[diplomat::attr(not(any(dotnet, kotlin, js)), disable)]
        pub fn set_issue_datetime_rfc3339(
            &mut self,
            value: &DiplomatStr,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let time = instant(value, "issue_datetime")?.to_utc();
                // The year has four digits, in UTC and in Riyadh, and an offset can move the
                // time out of them.
                let riyadh = time + chrono::Duration::hours(3);
                if [time, riyadh]
                    .iter()
                    .any(|time| !(0..=9999).contains(&chrono::Datelike::year(time)))
                {
                    return Err(core_error(inv_core::InvoiceError::InvalidTimestamp(
                        text(value)?.into(),
                    )));
                }
                self.update(|b| b.issue_datetime(time.into()))
            })
        }
        pub fn set_currency(&mut self, value: &DiplomatStr) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let value = inv_core::CurrencyCode::parse(text(value)?).map_err(core_error)?;
                self.update(|b| b.currency(value))
            })
        }
        /// Sets the hash of the invoice issued before this one, in Base64. It is not a checksum
        /// of the previous XML file, and the builder does not check it.
        pub fn set_previous_invoice_hash(
            &mut self,
            value: &DiplomatStr,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let value = inv_core::InvoiceHash::parse(text(value)?).map_err(core_error)?;
                self.update(|b| b.previous_invoice_hash(value))
            })
        }
        pub fn set_invoice_counter(&mut self, value: u64) -> Result<(), Box<BindingError>> {
            boundary(|| self.update(|b| b.invoice_counter(value)))
        }
        /// Set the invoice counter and the previous invoice hash together.
        ///
        /// Building fails if either was also set on its own to another value.
        pub fn set_chain_position(
            &mut self,
            value: &ChainPosition,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| self.update(|b| b.chain_position(value.0.clone())))
        }
        /// Does nothing: every line has its own VAT category.
        pub fn set_vat_category(&mut self, value: VatCategory) -> Result<(), Box<BindingError>> {
            #[allow(deprecated)] // Kept for callers of 0.8.
            boundary(|| self.update(|b| b.vat_category(value.into())))
        }
        pub fn set_flags(&mut self, value: u8) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let v = inv_core::InvoiceFlags::from_bits(value)
                    .ok_or_else(|| local_error(1, "invalid invoice flags"))?;
                self.update(|b| b.flags(v))
            })
        }
        pub fn set_seller(
            &mut self,
            name: &DiplomatStr,
            address: &Address,
            vat_id: &DiplomatStr,
            other_id: Option<&DiplomatStr>,
            scheme: Option<&DiplomatStr>,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let other = Self::other(other_id, scheme)?;
                let name = text(name)?;
                let vat_id = inv_core::VatId::parse(text(vat_id)?).map_err(core_error)?;
                let seller = inv_core::Party::<inv_core::SellerRole>::new(
                    name,
                    address.0.clone(),
                    vat_id,
                    other,
                );
                self.update(|b| b.seller(seller))?;
                self.1.seller = true;
                Ok(())
            })
        }
        pub fn set_buyer(
            &mut self,
            name: &DiplomatStr,
            address: &Address,
            vat_id: Option<&DiplomatStr>,
            other_id: Option<&DiplomatStr>,
            scheme: Option<&DiplomatStr>,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let other = Self::other(other_id, scheme)?;
                let name = text(name)?;
                let vat_id = optional_text(vat_id)?
                    .map(inv_core::VatId::parse)
                    .transpose()
                    .map_err(core_error)?;
                let buyer = inv_core::Party::<inv_core::BuyerRole>::new(
                    name,
                    address.0.clone(),
                    vat_id,
                    other,
                );
                self.update(|b| b.buyer(buyer))?;
                self.1.buyer = true;
                Ok(())
            })
        }
        pub fn add_line_item(
            &mut self,
            description: &DiplomatStr,
            quantity: &DiplomatStr,
            unit_code: &DiplomatStr,
            unit_price: &DiplomatStr,
            vat_rate: &DiplomatStr,
            category: VatCategory,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let line = inv_core::LineItem::new(
                    text(description)?,
                    decimal(quantity, "quantity")?,
                    text(unit_code)?,
                    decimal(unit_price, "unit_price")?,
                    decimal(vat_rate, "vat_rate")?,
                    category.into(),
                )
                .map_err(core_error)?;
                self.update(|b| b.line_item(line))
            })
        }
        pub fn build(&mut self) -> Result<Box<FinalizedInvoice>, Box<BindingError>> {
            boundary(|| {
                let b = self
                    .0
                    .take()
                    .ok_or_else(|| local_error(1, "builder has been consumed"))?;
                Ok(Box::new(FinalizedInvoice(Some(
                    b.build().map_err(core_error)?,
                ))))
            })
        }
    }
    #[diplomat::opaque_mut]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct FinalizedInvoice(pub(crate) Option<inv_core::FinalizedInvoice>);
    impl FinalizedInvoice {
        pub fn from_xml(value: &DiplomatStr) -> Result<Box<FinalizedInvoice>, Box<BindingError>> {
            boundary(|| {
                Ok(Box::new(FinalizedInvoice(Some(
                    inv_core::FinalizedInvoice::from_xml(text(value)?).map_err(core_error)?,
                ))))
            })
        }
        #[diplomat::attr(js, disable)]
        pub fn from_file(value: &DiplomatStr) -> Result<Box<FinalizedInvoice>, Box<BindingError>> {
            boundary(|| {
                Ok(Box::new(FinalizedInvoice(Some(
                    inv_core::FinalizedInvoice::from_file(text(value)?).map_err(core_error)?,
                ))))
            })
        }
        pub fn data(&self) -> Result<Box<InvoiceData>, Box<BindingError>> {
            boundary(|| Ok(Box::new(InvoiceData(self.get()?.data().clone()))))
        }
        pub fn totals(&self) -> Result<Box<InvoiceTotals>, Box<BindingError>> {
            boundary(|| Ok(Box::new(InvoiceTotals(self.get()?.totals().clone()))))
        }
        /// Fail unless the invoice has the position's counter and previous hash.
        ///
        /// The error has an issue for each value that differs. Nothing else is checked.
        pub fn ensure_chain_position(
            &self,
            position: &ChainPosition,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                self.get()?
                    .ensure_chain_position(&position.0)
                    .map_err(core_error)
            })
        }
        /// The Base64 invoice hash of this invoice's XML, calculated on each call. Signing does
        /// not change it. For an invoice read from XML, this is the hash of the XML written
        /// again, which can differ from the hash of the source text.
        pub fn compute_invoice_hash(
            &self,
            out: &mut DiplomatWrite,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.get()?.compute_invoice_hash().map_err(core_error)?, out))
        }
        /// Deprecated: the former name of `compute_invoice_hash`.
        pub fn hash(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            self.compute_invoice_hash(out)
        }
        pub fn xml(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.get()?.to_xml().map_err(core_error)?, out))
        }
        /// Prepare the invoice for an external signer (HSM, KMS, ...). The invoice stays usable.
        #[diplomat::attr(js, disable)]
        pub fn begin_signing(
            &self,
            certificate: &Certificate,
        ) -> Result<Box<PendingInvoiceSignature>, Box<BindingError>> {
            boundary(|| {
                let pending = self.get()?.begin_signing(&certificate.0);
                Ok(Box::new(PendingInvoiceSignature(
                    pending.map_err(core_error)?.into(),
                )))
            })
        }
        /// `begin_signing` at a time that you give (RFC 3339) instead of the time of the system
        /// clock. The certificate must be valid at that time, and it is the signing time in
        /// the invoice. For an application that decides with another clock, such as its
        /// database, and for tests. JavaScript's `begin_signing` passes the time of the host,
        /// because WASM has no clock.
        pub fn begin_signing_at(
            &self,
            certificate: &Certificate,
            signing_time: &DiplomatStr,
        ) -> Result<Box<PendingInvoiceSignature>, Box<BindingError>> {
            boundary(|| {
                let at = signing_instant(signing_time)?;
                let pending = self.get()?.begin_signing_at(&certificate.0, at);
                Ok(Box::new(PendingInvoiceSignature(
                    pending.map_err(core_error)?.into(),
                )))
            })
        }
    }
    #[diplomat::opaque_mut]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct SignedInvoice(pub(crate) Option<inv_core::SignedInvoice>);
    impl SignedInvoice {
        pub fn from_xml(value: &DiplomatStr) -> Result<Box<SignedInvoice>, Box<BindingError>> {
            boundary(|| {
                Ok(Box::new(SignedInvoice(Some(
                    inv_core::SignedInvoice::from_xml(text(value)?).map_err(core_error)?,
                ))))
            })
        }
        #[diplomat::attr(js, disable)]
        pub fn from_file(value: &DiplomatStr) -> Result<Box<SignedInvoice>, Box<BindingError>> {
            boundary(|| {
                Ok(Box::new(SignedInvoice(Some(
                    inv_core::SignedInvoice::from_file(text(value)?).map_err(core_error)?,
                ))))
            })
        }
        /// Read a signed invoice from its submission JSON, as version 0.5.0 or later wrote it,
        /// here or with `fatoora invoice-request`. The invoice keeps the exact XML and passes the
        /// same checks as signed XML. The UUID and the hash in the JSON must be those of the XML.
        /// Changes that the invoice hash leaves out, such as other line endings or comments, are
        /// not noticed.
        pub fn from_submission_json(
            json: &DiplomatStr,
        ) -> Result<Box<SignedInvoice>, Box<BindingError>> {
            boundary(|| {
                let invoice = inv_core::SignedInvoice::from_submission_json(text(json)?);
                Ok(Box::new(SignedInvoice(Some(invoice.map_err(core_error)?))))
            })
        }
        pub fn data(&self) -> Result<Box<InvoiceData>, Box<BindingError>> {
            boundary(|| Ok(Box::new(InvoiceData(self.get()?.data().clone()))))
        }
        pub fn totals(&self) -> Result<Box<InvoiceTotals>, Box<BindingError>> {
            boundary(|| Ok(Box::new(InvoiceTotals(self.get()?.totals().clone()))))
        }
        /// Fail unless the invoice has the position's counter and previous hash.
        ///
        /// The error has an issue for each value that differs. Nothing else is checked.
        pub fn ensure_chain_position(
            &self,
            position: &ChainPosition,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                self.get()?
                    .ensure_chain_position(&position.0)
                    .map_err(core_error)
            })
        }
        /// Check the invoice strictly, as the last step before you issue and send it.
        ///
        /// Runs every stage of the local ZATCA profile that applies, and checks that the invoice
        /// has the counter and previous hash of `position`, and that the signing certificate
        /// has the VAT number of the seller (the buyer, if self-billed), permits this type of
        /// invoice and is within its validity period. A certificate that states no VAT number
        /// or no invoice types gives a warning.
        ///
        /// Fails with a validation error if a check finds an error. The error has every
        /// finding and the report.
        ///
        /// `evaluated_at` is the RFC 3339 time for the time-dependent rules and the
        /// certificate, now if absent. Success does not mean that ZATCA accepts the invoice.
        pub fn validate_for_issuance(
            &self,
            position: &ChainPosition,
            evaluated_at: Option<&DiplomatStr>,
        ) -> Result<Box<LocallyValidatedInvoice>, Box<BindingError>> {
            boundary(|| {
                let evaluated_at = match evaluated_at {
                    Some(value) => instant(value, "evaluated_at")?,
                    #[cfg(not(target_arch = "wasm32"))]
                    None => chrono::Utc::now().fixed_offset(),
                    #[cfg(target_arch = "wasm32")]
                    None => return Err(local_error(1, "evaluated_at is required on WASM")),
                };
                inv_core::validation::Validator::new()
                    .validate_for_issuance(self.get()?, &position.0, evaluated_at)
                    .map(|validated| Box::new(LocallyValidatedInvoice(validated)))
                    .map_err(core_error)
            })
        }
        /// The Base64 invoice hash, calculated from the signed XML on each call. It always
        /// equals the stored hash, which needs no calculation.
        pub fn compute_invoice_hash(
            &self,
            out: &mut DiplomatWrite,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.get()?.compute_invoice_hash().map_err(core_error)?, out))
        }
        /// Deprecated: the former name of `compute_invoice_hash`.
        pub fn hash(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            self.compute_invoice_hash(out)
        }
        pub fn xml(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.get()?.xml(), out))
        }
        pub fn qr_code(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.get()?.qr_code(), out))
        }
        pub fn signature(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.get()?.signature(), out))
        }
        /// The public key of the signing certificate as Base64 DER text, not a `PublicKey`.
        pub fn public_key(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.get()?.public_key(), out))
        }
        /// The Base64 invoice hash stored in the signed XML. The next invoice needs it as its
        /// previous invoice hash. Signing and reading signed XML fail unless it matches the
        /// content. ZATCA's clearance does not change it.
        pub fn invoice_hash(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.get()?.invoice_hash(), out))
        }
        pub fn to_xml_base64(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.get()?.to_xml_base64(), out))
        }
        /// The JSON body that ZATCA receives when the invoice is reported, cleared or checked for
        /// compliance: the invoice hash, the UUID and the exact signed XML in Base64. It has no
        /// credentials, but it does contain the whole invoice, so do not log it. The order of the
        /// fields and the spacing may change between versions of this library.
        pub fn to_submission_json(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.get()?.to_submission_json(), out))
        }
        pub fn issuer(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.get()?.signed_properties().issuer(), out))
        }
        pub fn serial(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.get()?.signed_properties().serial(), out))
        }
        pub fn cert_hash(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.get()?.signed_properties().cert_hash(), out))
        }
        pub fn signed_props_hash(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.get()?.signed_properties().signed_props_hash(), out))
        }
        pub fn signing_time(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| {
                // The exported string keeps the XAdES form, without the `Z` suffix.
                let time = self.get()?.signed_properties().signing_time();
                write(time.as_str().trim_end_matches('Z'), out)
            })
        }
        // An `x_present`/`x` pair, merged into one nullable string by the facades:
        // both fail once the invoice is consumed (see `ValidationResponse`).
        /// Whether the invoice carries a ZATCA key signature.
        pub fn zatca_key_signature_present(&self) -> Result<bool, Box<BindingError>> {
            boundary(|| Ok(self.get()?.zatca_key_signature().is_some()))
        }
        /// Base64 signature value of the signing certificate, or null when absent.
        pub fn zatca_key_signature(
            &self,
            out: &mut DiplomatWrite,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let signature = self
                    .get()?
                    .zatca_key_signature()
                    .ok_or_else(|| local_error(1, "invoice has no ZATCA key signature"))?;
                write(signature, out)
            })
        }
        pub fn into_xml(&mut self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let invoice = self
                    .0
                    .take()
                    .ok_or_else(|| local_error(1, "invoice has been consumed"))?;
                write(invoice.into_xml(), out)
            })
        }
    }
    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct InvoiceData(pub(crate) inv_core::InvoiceData);
    impl InvoiceData {
        pub fn issue_time(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.issue_time(), out))
        }
        pub fn issue_date(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.issue_date(), out))
        }

        pub fn payment_means_len(&self) -> usize {
            self.0.payment_means().len()
        }
        pub fn payment_means(&self, index: usize) -> Result<Box<PaymentMeans>, Box<BindingError>> {
            boundary(|| {
                self.0
                    .payment_means()
                    .get(index)
                    .cloned()
                    .map(|v| Box::new(PaymentMeans(v)))
                    .ok_or_else(|| local_error(1, "payment index out of range"))
            })
        }

        pub fn purchase_order_id(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.purchase_order_id(), out)
        }

        pub fn contract_id(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.contract_id(), out)
        }

        pub fn payment_instruction(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.payment_instruction(), out)
        }

        pub fn actual_delivery_date(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(
                self.0
                    .delivery()
                    .and_then(|d| d.actual_date())
                    .map(|d| d.as_str()),
                out,
            )
        }
        pub fn latest_delivery_date(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(
                self.0
                    .delivery()
                    .and_then(|d| d.latest_date())
                    .map(|d| d.as_str()),
                out,
            )
        }
        pub fn tax_currency(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.tax_currency().map(|d| d.as_str()), out)
        }
        pub fn tax_currency_amount(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.tax_currency_amount().map(|d| d.to_string()), out)
        }
        pub fn adjustments_len(&self) -> usize {
            self.0.adjustments().len()
        }
        pub fn adjustment(&self, index: usize) -> Result<Box<AllowanceCharge>, Box<BindingError>> {
            boundary(|| {
                self.0
                    .adjustments()
                    .get(index)
                    .cloned()
                    .map(|v| Box::new(AllowanceCharge(v)))
                    .ok_or_else(|| local_error(1, "adjustment index out of range"))
            })
        }

        pub fn id(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.id(), out))
        }
        pub fn uuid(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.uuid(), out))
        }
        pub fn previous_invoice_hash(
            &self,
            out: &mut DiplomatWrite,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.previous_invoice_hash(), out))
        }
        pub fn payment_means_code(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.payment_means_code(), out))
        }
        pub fn currency(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.currency().as_str(), out))
        }
        /// The issue time on the clock that the invoice states, as RFC 3339 text:
        /// `2026-03-01T00:30:00+03:00` for Riyadh time, or with a final `Z` for UTC. The builder
        /// takes this text, so a new invoice can state the same date and time. An imported time of
        /// 24:00:00 reads as 00:00:00 on the next day.
        pub fn issue_datetime(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.issue_datetime().to_string(), out))
        }
        pub fn invoice_level_charge(
            &self,
            out: &mut DiplomatWrite,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.invoice_level_charge().to_string(), out))
        }
        pub fn invoice_level_discount(
            &self,
            out: &mut DiplomatWrite,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.invoice_level_discount().to_string(), out))
        }
        pub fn allowance_reason(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.allowance_reason(), out)
        }
        pub fn invoice_counter(&self) -> u64 {
            self.0.invoice_counter()
        }
        /// Get the VAT category of the first line. The VAT breakdown of the totals has all of them.
        pub fn vat_category(&self) -> VatCategory {
            #[allow(deprecated)] // Kept for callers of 0.8.
            self.0.vat_category().into()
        }
        pub fn flags(&self) -> u8 {
            self.0.flags().bits()
        }
        pub fn invoice_type_kind(&self) -> InvoiceTypeKind {
            match self.0.invoice_type() {
                inv_core::InvoiceType::Tax(_) => InvoiceTypeKind::Tax,
                inv_core::InvoiceType::Prepayment(_) => InvoiceTypeKind::Prepayment,
                inv_core::InvoiceType::CreditNote(..) => InvoiceTypeKind::CreditNote,
                inv_core::InvoiceType::DebitNote(..) => InvoiceTypeKind::DebitNote,
            }
        }
        pub fn invoice_sub_type(&self) -> InvoiceSubType {
            if self.0.invoice_type().is_simplified() {
                InvoiceSubType::Simplified
            } else {
                InvoiceSubType::Standard
            }
        }
        pub fn seller(&self) -> Result<Box<Party>, Box<BindingError>> {
            boundary(|| Ok(Box::new(party(self.0.seller()))))
        }
        pub fn buyer(&self) -> Result<Option<Box<Party>>, Box<BindingError>> {
            boundary(|| Ok(self.0.buyer().map(|p| Box::new(party(p)))))
        }
        pub fn note(&self) -> Result<Option<Box<InvoiceNote>>, Box<BindingError>> {
            boundary(|| {
                Ok(self
                    .0
                    .notes()
                    .first()
                    .cloned()
                    .map(|v| Box::new(InvoiceNote(v))))
            })
        }
        pub fn line_items_len(&self) -> usize {
            self.0.line_items().len()
        }
        pub fn line_item(&self, index: usize) -> Result<Box<InvoiceLineItem>, Box<BindingError>> {
            boundary(|| {
                self.0
                    .line_items()
                    .get(index)
                    .cloned()
                    .map(|v| Box::new(InvoiceLineItem(v)))
                    .ok_or_else(|| local_error(1, "line item index out of bounds"))
            })
        }
        pub fn original_invoice_ref(
            &self,
        ) -> Result<Option<Box<OriginalInvoiceRef>>, Box<BindingError>> {
            boundary(|| {
                Ok(self
                    .0
                    .billing_references()
                    .first()
                    .cloned()
                    .map(|v| Box::new(OriginalInvoiceRef(v))))
            })
        }
        pub fn original_invoice_reason(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.payment_instruction(), out)
        }
        pub fn notes_len(&self) -> usize {
            self.0.notes().len()
        }
        pub fn note_at(&self, index: usize) -> Result<Box<InvoiceNote>, Box<BindingError>> {
            boundary(|| {
                self.0
                    .notes()
                    .get(index)
                    .cloned()
                    .map(|v| Box::new(InvoiceNote(v)))
                    .ok_or_else(|| local_error(1, "note index out of range"))
            })
        }
        pub fn billing_references_len(&self) -> usize {
            self.0.billing_references().len()
        }
        pub fn billing_reference(
            &self,
            index: usize,
        ) -> Result<Box<OriginalInvoiceRef>, Box<BindingError>> {
            boundary(|| {
                self.0
                    .billing_references()
                    .get(index)
                    .cloned()
                    .map(|v| Box::new(OriginalInvoiceRef(v)))
                    .ok_or_else(|| local_error(1, "reference index out of range"))
            })
        }
    }
    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct InvoiceLineItem(pub(crate) inv_core::LineItem);
    impl InvoiceLineItem {
        /// The exact value as JSON, for a binding that keeps no native object.
        #[diplomat::attr(not(any(dart, dotnet, kotlin)), disable)]
        pub fn to_json(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write_json(&self.0, out))
        }
        /// Restore a value from its own `to_json`. Not for other JSON: nothing is checked.
        #[diplomat::attr(not(any(dart, dotnet, kotlin)), disable)]
        pub fn from_json(json: &DiplomatStr) -> Result<Box<InvoiceLineItem>, Box<BindingError>> {
            boundary(|| Ok(Box::new(Self(read_json(json)?))))
        }
        pub fn item_gross_price(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.item_gross_price().map(|v| v.to_string()), out)
        }
        pub fn item_price_discount(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.item_price_discount().map(|v| v.to_string()), out)
        }
        pub fn item_price_base_quantity(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(
                self.0.item_price_base_quantity().map(|v| v.to_string()),
                out,
            )
        }
        pub fn item_price_base_quantity_unit_code(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.item_price_base_quantity_unit_code(), out)
        }
        pub fn adjustments_len(&self) -> usize {
            self.0.adjustments().len()
        }
        pub fn adjustment(&self, index: usize) -> Result<Box<Adjustment>, Box<BindingError>> {
            boundary(|| {
                self.0
                    .adjustments()
                    .get(index)
                    .map(|v| Box::new(Adjustment(v.adjustment().clone())))
                    .ok_or_else(|| local_error(1, "adjustment index out of range"))
            })
        }
        pub fn adjustment_kind(&self, index: usize) -> Result<AdjustmentKind, Box<BindingError>> {
            boundary(|| {
                self.0
                    .adjustments()
                    .get(index)
                    .map(|v| v.kind().into())
                    .ok_or_else(|| local_error(1, "adjustment index out of range"))
            })
        }
        pub fn item_seller_identifier(&self) -> Result<Option<Box<OtherId>>, Box<BindingError>> {
            boundary(|| {
                Ok(self
                    .0
                    .item_seller_identifier()
                    .cloned()
                    .map(|v| Box::new(OtherId(v))))
            })
        }
        pub fn item_buyer_identifier(&self) -> Result<Option<Box<OtherId>>, Box<BindingError>> {
            boundary(|| {
                Ok(self
                    .0
                    .item_buyer_identifier()
                    .cloned()
                    .map(|v| Box::new(OtherId(v))))
            })
        }
        pub fn item_standard_identifier(&self) -> Result<Option<Box<OtherId>>, Box<BindingError>> {
            boundary(|| {
                Ok(self
                    .0
                    .item_standard_identifier()
                    .cloned()
                    .map(|v| Box::new(OtherId(v))))
            })
        }

        /// Creates the line that deducts an invoice for an advance payment. ZATCA requires the ID,
        /// issue date and issue time of that invoice; its document type code is set to `386`.
        /// `paid` is the amount before VAT and the VAT that it states; a rate that it omits is
        /// stated as zero. The line itself is zero, and has the VAT category and rate of `paid`. If
        /// the advance invoice has more VAT categories or rates, start with one that this invoice
        /// also sells, and add the others as further tax subtotals of the line. Building the
        /// invoice adds up the prepaid amount.
        pub fn prepayment(
            description: &DiplomatStr,
            reference: &OriginalInvoiceRef,
            paid: &VatBreakdown,
        ) -> Result<Box<InvoiceLineItem>, Box<BindingError>> {
            boundary(|| {
                inv_core::LineItem::prepayment(
                    text(description)?,
                    reference.0.clone(),
                    paid.0.clone(),
                )
                .map(|line| Box::new(Self(line)))
                .map_err(core_error)
            })
        }

        pub fn with_document_reference(
            &self,
            reference: &OriginalInvoiceRef,
        ) -> Result<Box<InvoiceLineItem>, Box<BindingError>> {
            boundary(|| {
                Ok(Box::new(Self(
                    self.0.clone().document_reference(reference.0.clone()),
                )))
            })
        }
        pub fn with_tax_subtotal(
            &self,
            subtotal: &VatBreakdown,
        ) -> Result<Box<InvoiceLineItem>, Box<BindingError>> {
            boundary(|| {
                Ok(Box::new(Self(
                    self.0.clone().tax_subtotal(subtotal.0.clone()),
                )))
            })
        }
        pub fn document_references_len(&self) -> usize {
            self.0.document_references().len()
        }
        pub fn document_reference(
            &self,
            index: usize,
        ) -> Result<Box<OriginalInvoiceRef>, Box<BindingError>> {
            boundary(|| {
                self.0
                    .document_references()
                    .get(index)
                    .cloned()
                    .map(|r| Box::new(OriginalInvoiceRef(r)))
                    .ok_or_else(|| local_error(1, "reference index out of range"))
            })
        }
        pub fn tax_subtotals_len(&self) -> usize {
            self.0.tax_subtotals().len()
        }
        pub fn tax_subtotal(&self, index: usize) -> Result<Box<VatBreakdown>, Box<BindingError>> {
            boundary(|| {
                self.0
                    .tax_subtotals()
                    .get(index)
                    .cloned()
                    .map(|r| Box::new(VatBreakdown(r)))
                    .ok_or_else(|| local_error(1, "subtotal index out of range"))
            })
        }

        pub fn new(
            description: &DiplomatStr,
            quantity: &DiplomatStr,
            unit_code: &DiplomatStr,
            unit_price: &DiplomatStr,
            rate: &DiplomatStr,
            category: VatCategory,
        ) -> Result<Box<InvoiceLineItem>, Box<BindingError>> {
            boundary(|| {
                Ok(Box::new(Self(
                    inv_core::LineItem::new(
                        text(description)?,
                        decimal(quantity, "quantity")?,
                        text(unit_code)?,
                        decimal(unit_price, "unit_price")?,
                        decimal(rate, "rate")?,
                        category.into(),
                    )
                    .map_err(core_error)?,
                )))
            })
        }
        pub fn with_metadata(
            &self,
            id: Option<&DiplomatStr>,
            exemption: &TaxExemption,
        ) -> Result<Box<InvoiceLineItem>, Box<BindingError>> {
            boundary(|| {
                let mut item = self.0.clone().with_exemption(exemption.0.clone());
                if let Some(id) = optional_text(id)? {
                    item = item.with_id(id);
                }
                Ok(Box::new(Self(item)))
            })
        }
        pub fn id(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.id(), out)
        }
        pub fn exemption(&self) -> Result<Box<TaxExemption>, Box<BindingError>> {
            boundary(|| Ok(Box::new(TaxExemption(self.0.exemption().clone()))))
        }

        pub fn description(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.description(), out))
        }
        pub fn unit_code(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.unit_code(), out))
        }
        pub fn quantity(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.quantity().to_string(), out))
        }
        pub fn unit_price(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.unit_price().to_string(), out))
        }
        pub fn total_amount(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.total_amount().to_string(), out))
        }
        pub fn vat_rate(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.vat_rate().to_string(), out))
        }
        pub fn vat_amount(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.vat_amount().to_string(), out))
        }
        pub fn has_vat_rate(&self) -> bool {
            self.0.has_vat_rate()
        }
        pub fn has_tax_total(&self) -> bool {
            self.0.has_tax_total()
        }
        pub fn has_gross_amount(&self) -> bool {
            self.0.has_gross_amount()
        }
        /// The line amount with VAT (KSA-12, `cbc:RoundingAmount`), as the XML states it: the
        /// total amount plus the VAT amount. Absent if the line leaves it out of the XML.
        pub fn gross_amount(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.gross_amount().map(|v| v.to_string()), out)
        }
        pub fn vat_category(&self) -> VatCategory {
            self.0.vat_category().into()
        }
    }
    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct InvoiceTotals(pub(crate) inv_core::InvoiceTotals);
    impl InvoiceTotals {
        pub fn vat_breakdown_len(&self) -> usize {
            self.0.vat_breakdown().len()
        }
        pub fn vat_breakdown(&self, index: usize) -> Result<Box<VatBreakdown>, Box<BindingError>> {
            boundary(|| {
                self.0
                    .vat_breakdown()
                    .get(index)
                    .cloned()
                    .map(|v| Box::new(VatBreakdown(v)))
                    .ok_or_else(|| local_error(1, "VAT breakdown index out of range"))
            })
        }

        pub fn tax_inclusive(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.tax_inclusive_amount().to_string(), out))
        }
        pub fn tax_amount(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.tax_amount().to_string(), out))
        }
        pub fn line_extension(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.line_extension().to_string(), out))
        }
        pub fn allowance_total(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.allowance_total().to_string(), out))
        }
        pub fn charge_total(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.charge_total().to_string(), out))
        }
        pub fn taxable_amount(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.taxable_amount().to_string(), out))
        }
        pub fn prepaid_amount(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.prepaid_amount().to_string(), out))
        }
        pub fn payable_rounding_amount(
            &self,
            out: &mut DiplomatWrite,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.payable_rounding_amount().to_string(), out))
        }
        pub fn payable_amount(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.payable_amount().to_string(), out))
        }
    }
    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct Xml;
    impl Xml {
        /// Prepare invoice XML for an external signer (HSM, KMS, ...).
        #[diplomat::attr(js, disable)]
        pub fn begin_signing(
            xml: &DiplomatStr,
            certificate: &Certificate,
        ) -> Result<Box<PendingXmlSignature>, Box<BindingError>> {
            boundary(|| {
                let pending = inv_core::xml::begin_signing(text(xml)?, &certificate.0);
                Ok(Box::new(PendingXmlSignature(
                    pending.map_err(core_error)?.into(),
                )))
            })
        }
        /// `begin_signing` at a time that you give (RFC 3339) instead of the time of the system
        /// clock. The certificate must be valid at that time, and it is the signing time in
        /// the invoice. For an application that decides with another clock, such as its
        /// database, and for tests. JavaScript's `begin_signing` passes the time of the host,
        /// because WASM has no clock.
        pub fn begin_signing_at(
            xml: &DiplomatStr,
            certificate: &Certificate,
            signing_time: &DiplomatStr,
        ) -> Result<Box<PendingXmlSignature>, Box<BindingError>> {
            boundary(|| {
                let at = signing_instant(signing_time)?;
                let pending = inv_core::xml::begin_signing_at(text(xml)?, &certificate.0, at);
                Ok(Box::new(PendingXmlSignature(
                    pending.map_err(core_error)?.into(),
                )))
            })
        }
        /// Run the local ZATCA validation profile and return its owned report.
        ///
        /// Inspect `is_valid` before acceptance. Options default when absent;
        /// `options_json` is limited to 4 KiB. Validation needs no configuration:
        /// it mirrors the stateless core `Validator::validate_zatca`.
        #[diplomat::attr(any(dotnet, kotlin), disable)]
        pub fn validate_zatca(
            xml: &DiplomatStr,
            options_json: Option<&DiplomatStr>,
        ) -> Result<Box<ZatcaValidationReport>, Box<BindingError>> {
            boundary(|| {
                let options = match options_json {
                    None => inv_core::validation::ZatcaValidationOptions::default(),
                    Some(value) => {
                        if value.len() > 4096 {
                            return Err(local_error(1, "options_json exceeds 4 KiB"));
                        }
                        serde_json::from_str(text(value)?).map_err(|error| {
                            local_error(1, &format!("Invalid validation options: {error}"))
                        })?
                    }
                };
                validate_zatca(xml, &options)
            })
        }
        /// `validate_zatca` with the options as arguments instead of JSON.
        ///
        /// `previous_invoice_hash` is the hash of the invoice before this one: without it the
        /// stage that needs it reports `ContextRequired`, and the report is incomplete.
        /// `evaluated_at` is the RFC 3339 time for the time-dependent rules, now if absent.
        #[diplomat::attr(not(any(c, cpp, dotnet, kotlin)), disable)]
        pub fn validate_zatca_with_previous_invoice_hash(
            xml: &DiplomatStr,
            previous_invoice_hash: Option<&DiplomatStr>,
            evaluated_at: Option<&DiplomatStr>,
        ) -> Result<Box<ZatcaValidationReport>, Box<BindingError>> {
            boundary(|| {
                let options = inv_core::validation::ZatcaValidationOptions {
                    previous_invoice_hash: optional_text(previous_invoice_hash)?
                        .map(inv_core::InvoiceHash::parse)
                        .transpose()
                        .map_err(core_error)?,
                    evaluated_at: evaluated_at
                        .map(|value| instant(value, "evaluated_at"))
                        .transpose()?,
                };
                validate_zatca(xml, &options)
            })
        }

        /// Check the XML against the UBL schema and business rules, mirroring core
        /// `Validator::validate_xml`. Returns true or a validation error.
        pub fn validate(xml: &DiplomatStr) -> Result<bool, Box<BindingError>> {
            boundary(|| {
                inv_core::validation::Validator::new()
                    .validate_xml(text(xml)?)
                    .map(|()| true)
                    .map_err(core_error)
            })
        }
        /// The Base64 invoice hash of invoice XML, signed or not. This is not a
        /// checksum of the text: the signature and the QR code are left out. It does not
        /// check the signature or the hash inside the invoice.
        pub fn compute_invoice_hash(
            xml: &DiplomatStr,
            out: &mut DiplomatWrite,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let hash = inv_core::compute_invoice_hash(text(xml)?).map_err(core_error)?;
                write(hash, out)
            })
        }
        /// Deprecated: the former name of `compute_invoice_hash`.
        pub fn hash(xml: &DiplomatStr, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            Self::compute_invoice_hash(xml, out)
        }
    }
}
impl ffi::InvoiceBuilder {
    fn document_adjustment(
        kind: inv_core::AdjustmentKind,
        value: &ffi::Adjustment,
        category: ffi::VatCategory,
        rate: &[u8],
        exemption: &ffi::TaxExemption,
    ) -> Result<inv_core::DocumentAdjustment, Box<BindingError>> {
        // Report an invalid calculation when the adjustment is added.
        value
            .0
            .document_value(kind)
            .map_err(crate::common::core_error)?;
        Ok(inv_core::DocumentAdjustment::new(
            value.0.clone(),
            category.into(),
            decimal(rate, "rate")?,
        )
        .with_exemption(exemption.0.clone()))
    }
    fn update(
        &mut self,
        f: impl FnOnce(inv_core::InvoiceBuilder) -> inv_core::InvoiceBuilder,
    ) -> Result<(), Box<BindingError>> {
        let b = self
            .0
            .take()
            .ok_or_else(|| local_error(1, "builder has been consumed"))?;
        self.0 = Some(f(b));
        Ok(())
    }
    fn other(
        value: Option<&[u8]>,
        scheme: Option<&[u8]>,
    ) -> Result<Option<inv_core::OtherId>, Box<BindingError>> {
        match value {
            None => Ok(None),
            Some(v) => Ok(Some(match scheme {
                None => inv_core::OtherId::new(text(v)?),
                Some(s) => inv_core::OtherId::with_scheme(text(v)?, text(s)?),
            })),
        }
    }
}
impl ffi::FinalizedInvoice {
    pub(crate) fn get(&self) -> Result<&inv_core::FinalizedInvoice, Box<BindingError>> {
        self.0
            .as_ref()
            .ok_or_else(|| local_error(1, "invoice has been consumed"))
    }
}
impl ffi::SignedInvoice {
    pub(crate) fn get(&self) -> Result<&inv_core::SignedInvoice, Box<BindingError>> {
        self.0
            .as_ref()
            .ok_or_else(|| local_error(1, "invoice has been consumed"))
    }
}

impl ffi::LineItemBuilder {
    fn update(
        &mut self,
        f: impl FnOnce(inv_core::LineItemBuilder) -> inv_core::LineItemBuilder,
    ) -> Result<(), Box<BindingError>> {
        let b = self
            .0
            .take()
            .ok_or_else(|| local_error(1, "line builder consumed"))?;
        self.0 = Some(f(b));
        Ok(())
    }
}

#[cfg(test)]
mod json_tests {
    use super::ffi::{
        Address, Adjustment, AllowanceCharge, InvoiceLineItem, OriginalInvoiceRef, PaymentMeans,
        TaxExemption, VatBreakdown,
    };
    use crate::common::test_support::written;
    use fatoora_core::Decimal;
    use fatoora_core::invoice::{self as core, AdjustmentKind, VatCategory};

    fn d(value: &str) -> Decimal {
        Decimal::parse(value).unwrap()
    }

    macro_rules! round_trips {
        ($type:ident, $value:expr) => {{
            let value = $type($value);
            let json = written(|out| assert!(value.to_json(out).is_ok()));
            let restored = $type::from_json(json.as_bytes()).ok().unwrap();
            assert_eq!(restored.0, value.0);
            assert!($type::from_json(b"{").is_err());
        }};
    }

    #[test]
    fn values_survive_json_exactly() {
        let exemption = || {
            core::TaxExemption::default()
                .with_reason_code("VATEX-SA-29")
                .with_reason("خدمات مالية")
        };
        let reference = || {
            core::OriginalInvoiceRef::new("INV-0")
                .with_uuid(core::InvoiceUuid::parse("uuid-0").unwrap())
                .with_issue_date("2024-01-31".parse().unwrap())
                .with_document_type_code("386")
        };
        let subtotal = || {
            core::VatBreakdown::new(VatCategory::OutOfScope, d("0"), d("100"), d("0"))
                .unwrap()
                .with_exemption(exemption())
                .omit_vat_rate()
                .unwrap()
        };
        let share = || core::Adjustment::percent_of(d("200"), d("12.5")).with_reason("Sale");
        round_trips!(TaxExemption, exemption());
        round_trips!(OriginalInvoiceRef, reference());
        round_trips!(VatBreakdown, subtotal());
        round_trips!(Adjustment, share());
        round_trips!(Adjustment, share().supplied_amount(d("25")));
        round_trips!(
            Address,
            core::Address::new(
                core::CountryCode::parse("SA").unwrap(),
                "الرياض",
                "King Fahd",
                "1234",
                "12345"
            )
            .with_province("Riyadh")
        );
        round_trips!(
            PaymentMeans,
            core::PaymentMeans::new("30")
                .with_instruction_note("Returned")
                .with_payee_financial_account(
                    core::PaymentAccount::default().with_payment_account_identifier("SA03"),
                )
        );
        round_trips!(
            AllowanceCharge,
            core::AllowanceCharge::new(
                AdjustmentKind::Allowance,
                d("5.25"),
                VatCategory::OutOfScope,
                d("0")
            )
            .with_exemption(exemption())
            .with_tax_category_count(2)
            .omit_vat_rate()
        );
        // Precision beyond a double, and amounts the constructor would calculate.
        let precise = core::LineItem::new(
            "Item",
            d("1234.567890123456789"),
            "PCE",
            d("0.1"),
            d("15"),
            VatCategory::Standard,
        )
        .unwrap()
        .with_id("7")
        .document_reference(reference())
        .tax_subtotal(subtotal());
        round_trips!(InvoiceLineItem, precise);
        let adjusted = core::LineItemBuilder::default()
            .item_name("Item")
            .invoiced_quantity(d("1"))
            .invoiced_quantity_unit_code("PCE")
            .item_net_price(d("10"))
            .vat_rate(d("15"))
            .vat_category(VatCategory::Standard)
            .charge(core::Adjustment::amount(d("3")))
            .allowance(core::Adjustment::amount(d("2")))
            .build()
            .unwrap();
        round_trips!(InvoiceLineItem, adjusted);
    }
}
