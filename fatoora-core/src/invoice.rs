//! Invoice domain types and builders.
use crate::Decimal;
mod builder;
mod chain;
mod line_builder;
pub use line_builder::{Adjustment, DocumentAdjustment, LineAdjustment, LineItemBuilder};
mod flags;
pub use flags::{InvoiceFlagNames, InvoiceFlags, InvoiceFlagsIter};
mod qr;
pub mod sign;
mod submission;
pub mod validation;
pub mod xml;
use builder::InvoiceView;
pub use builder::{FinalizedInvoice, InvoiceBuilder, SignedInvoice};
pub use chain::ChainPosition;
pub use qr::{QrCodeError, QrResult};
pub use submission::SubmissionJsonProblem;
pub use xml::parse::ParseError;

use chrono::{NaiveDate, NaiveDateTime};
use iso_currency::Currency as IsoCurrency;
use isocountry::CountryCode as IsoCountryCode;
use serde::{Deserialize, Serialize};
use std::marker::PhantomData;
use std::str::FromStr;
use thiserror::Error;

type Result<T> = std::result::Result<T, InvoiceError>;

// Keep the same named newtype representation as derived Serialize, while routing
// the inner string through each wrapper's validating constructor.
macro_rules! deserialize_validated_string {
    ($($wrapper:ident),+ $(,)?) => {
        $(
            impl<'de> Deserialize<'de> for $wrapper {
                fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
                where
                    D: serde::Deserializer<'de>,
                {
                    struct WrapperVisitor;

                    impl<'de> serde::de::Visitor<'de> for WrapperVisitor {
                        type Value = $wrapper;

                        fn expecting(
                            &self,
                            formatter: &mut std::fmt::Formatter<'_>,
                        ) -> std::fmt::Result {
                            formatter.write_str(concat!("a valid ", stringify!($wrapper), " newtype"))
                        }

                        fn visit_newtype_struct<D>(
                            self,
                            deserializer: D,
                        ) -> std::result::Result<Self::Value, D::Error>
                        where
                            D: serde::Deserializer<'de>,
                        {
                            let value = String::deserialize(deserializer)?;
                            $wrapper::parse(value).map_err(serde::de::Error::custom)
                        }
                    }

                    deserializer.deserialize_newtype_struct(stringify!($wrapper), WrapperVisitor)
                }
            }
        )+
    };
}

deserialize_validated_string!(
    CountryCode,
    CurrencyCode,
    InvoiceTimestamp,
    InvoiceDate,
    InvoiceTime,
    VatId,
    InvoiceUuid,
    InvoiceHash
);

/// Invoice-related errors.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum InvoiceError {
    /// A monetary or quantity value could not be parsed or represented as a [`Decimal`].
    #[error(transparent)]
    Decimal(#[from] crate::DecimalError),
    /// One or more field-level validation issues; see [`ValidationError::issues`].
    #[error(transparent)]
    Validation(#[from] ValidationError),
    /// The input (upper-cased) is not an ISO 3166-1 alpha-2 or alpha-3 country code.
    #[error("Invalid country code: {0}")]
    InvalidCountryCode(String),
    /// The input (upper-cased) is not an ISO 4217 currency code.
    #[error("Invalid currency code: {0}")]
    InvalidCurrencyCode(String),
    /// The input is not a valid `YYYY-MM-DDTHH:MM:SSZ` timestamp or `HH:MM:SS[Z]` time.
    #[error("Invalid invoice timestamp: {0}")]
    InvalidTimestamp(String),
    /// The input is not a valid `YYYY-MM-DD` calendar date.
    #[error("Invalid invoice date: {0}")]
    InvalidIssueDate(String),
    /// The seller party has no VAT registration number.
    #[error("Missing VAT ID for seller")]
    MissingVatForSeller,
    /// The buyer party has no identifier.
    #[error("Missing Buyer ID for buyer")]
    MissingBuyerId,
    /// A VAT ID was empty after trimming whitespace.
    #[error("Invalid VAT ID format")]
    InvalidVatFormat,
}

impl InvoiceError {
    /// Returns the coarse [`ErrorKind`](crate::ErrorKind) shared with [`crate::Error`] and the bindings.
    ///
    /// [`Validation`](Self::Validation) maps to `Validation`; every other variant maps to `InvalidInput`.
    pub fn kind(&self) -> crate::ErrorKind {
        match self {
            Self::Decimal(_) => crate::ErrorKind::InvalidInput,
            Self::Validation(_) => crate::ErrorKind::Validation,
            Self::InvalidCountryCode(_)
            | Self::InvalidCurrencyCode(_)
            | Self::InvalidTimestamp(_)
            | Self::InvalidIssueDate(_)
            | Self::MissingVatForSeller
            | Self::MissingBuyerId
            | Self::InvalidVatFormat => crate::ErrorKind::InvalidInput,
        }
    }
}

/// Structured validation error with field-level issues.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ValidationError {
    issues: Vec<ValidationIssue>,
}

impl std::fmt::Display for ValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("invoice validation failed")?;
        for issue in &self.issues {
            write!(f, "; {:?}: {:?}", issue.field, issue.kind)?;
            if let Some(index) = issue.line_item_index {
                write!(f, " at line {}", index + 1)?;
            }
            if let (Some(supplied), Some(expected)) = (issue.supplied, issue.expected) {
                write!(f, ", supplied {supplied}, expected {expected}")?;
            }
        }
        Ok(())
    }
}
impl std::error::Error for ValidationError {}
impl ValidationError {
    /// Creates an error from a list of issues, preserving their order.
    pub fn new(issues: Vec<ValidationIssue>) -> Self {
        Self { issues }
    }

    /// Returns the individual issues, in the order they were found.
    pub fn issues(&self) -> &[ValidationIssue] {
        &self.issues
    }
}

impl InvoiceError {
    /// Says which line a validation error of one line belongs to.
    pub(crate) fn at_line(mut self, index: usize) -> Self {
        if let Self::Validation(error) = &mut self {
            for issue in &mut error.issues {
                issue.line_item_index = Some(index);
            }
        }
        self
    }
}

/// Single validation issue.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ValidationIssue {
    field: InvoiceField,
    kind: ValidationKind,
    line_item_index: Option<usize>,
    supplied: Option<Decimal>,
    expected: Option<Decimal>,
}

impl ValidationIssue {
    fn mismatch(field: InvoiceField, supplied: Decimal, expected: Decimal) -> Self {
        Self {
            field,
            kind: ValidationKind::Mismatch,
            line_item_index: None,
            supplied: Some(supplied),
            expected: Some(expected),
        }
    }
    /// For [`ValidationKind::Mismatch`] issues on computed amounts and the invoice counter,
    /// the value the caller supplied.
    ///
    /// `None` for issues created with [`ValidationIssue::new`].
    pub fn supplied(&self) -> Option<Decimal> {
        self.supplied
    }
    /// For [`ValidationKind::Mismatch`] issues on computed amounts and the invoice counter,
    /// the value the SDK calculated.
    ///
    /// `None` for issues created with [`ValidationIssue::new`].
    pub fn expected(&self) -> Option<Decimal> {
        self.expected
    }

    /// Creates an issue for `field`, optionally tied to a zero-based line item index.
    ///
    /// The supplied/expected amounts are left unset.
    pub fn new(field: InvoiceField, kind: ValidationKind, line_item_index: Option<usize>) -> Self {
        Self {
            field,
            kind,
            line_item_index,
            supplied: None,
            expected: None,
        }
    }

    /// Returns the invoice field the issue refers to.
    pub fn field(&self) -> InvoiceField {
        self.field
    }

    /// Returns what is wrong with the field.
    pub fn kind(&self) -> ValidationKind {
        self.kind
    }

    /// Returns the zero-based index of the offending line item, if the issue is line-specific.
    pub fn line_item_index(&self) -> Option<usize> {
        self.line_item_index
    }
}

#[non_exhaustive]
/// Field associated with a validation issue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum InvoiceField {
    /// Invoice number (`cbc:ID`).
    Id,
    /// Invoice UUID (`cbc:UUID`).
    Uuid,
    /// Issue date and time.
    IssueDateTime,
    /// Invoice or tax currency.
    Currency,
    /// Previous invoice hash (PIH).
    PreviousInvoiceHash,
    /// Invoice counter value (ICV).
    InvoiceCounter,
    /// Seller party.
    Seller,
    /// Buyer party.
    Buyer,
    /// The invoice's line items as a whole. `Missing` means that there are none, or that every line
    /// deducts an advance payment and none sells something.
    LineItems,
    /// Payment means code.
    PaymentMeansCode,
    /// Payment instruction note.
    PaymentInstruction,
    /// ID of the original invoice referenced by a credit or debit note.
    OriginalInvoiceId,
    /// Purchase order ID.
    PurchaseOrderId,
    /// Contract ID.
    ContractId,
    /// Identifier of the seller besides the VAT number, or its scheme.
    SellerIdentifier,
    /// Identifier of the buyer besides the VAT number, or its scheme.
    BuyerIdentifier,
    /// VAT category of a line, allowance/charge or VAT breakdown.
    VatCategory,
    /// VAT exemption reason of a VAT category and rate.
    TaxExemption,
    /// VAT rate of a VAT breakdown.
    VatBreakdownRate,
    /// Taxable amount of a VAT breakdown.
    VatBreakdownTaxableAmount,
    /// VAT amount of a VAT breakdown.
    VatBreakdownTaxAmount,
    /// Total VAT amount in the tax currency.
    TaxCurrencyAmount,
    /// Amount that was already paid.
    PrepaidAmount,
    /// Rounding of the payable amount.
    PayableRoundingAmount,
    /// Line item ID.
    LineItemId,
    /// ID of a document reference on a line item.
    LineItemDocumentReferenceId,
    /// Line item description (item name).
    LineItemDescription,
    /// Seller's identifier for the item, or its scheme.
    LineItemSellerIdentifier,
    /// Buyer's identifier for the item, or its scheme.
    LineItemBuyerIdentifier,
    /// Standard identifier for the item, or its scheme.
    LineItemStandardIdentifier,
    /// Line item unit of measure code.
    LineItemUnitCode,
    /// Line item quantity.
    LineItemQuantity,
    /// Line item unit price, after the price discount.
    LineItemUnitPrice,
    /// Line item gross price, before the price discount.
    LineItemGrossPrice,
    /// Discount on the price of a line item.
    LineItemPriceDiscount,
    /// Quantity that the price of a line item applies to.
    LineItemPriceBaseQuantity,
    /// Unit of measure code of the price base quantity.
    LineItemPriceBaseQuantityUnitCode,
    /// Line item allowance (discount).
    LineItemAllowance,
    /// Line item charge.
    LineItemCharge,
    /// Line item net total amount.
    LineItemTotalAmount,
    /// Line item VAT rate.
    LineItemVatRate,
    /// Line item VAT amount.
    LineItemVatAmount,
    /// Line item amount including VAT.
    LineItemGrossAmount,
    /// Document-level allowance (discount).
    InvoiceLevelDiscount,
    /// Document-level charge.
    InvoiceLevelCharge,
}

#[non_exhaustive]
/// Classification of validation issues.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ValidationKind {
    /// A required value was not supplied.
    Missing,
    /// A value was supplied but is empty or blank.
    Empty,
    /// A value does not have the expected format.
    InvalidFormat,
    /// A numeric value is outside its allowed range (for example, negative).
    OutOfRange,
    /// A value disagrees with the value calculated from other fields.
    Mismatch,
}

/// Country code wrapper with ISO validation.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct CountryCode(String);

impl CountryCode {
    /// Parses an ISO 3166-1 alpha-2 or alpha-3 code (case-insensitive, trimmed) and
    /// normalizes it to upper-case alpha-3 (for example `"sa"` becomes `"SAU"`).
    ///
    /// # Errors
    /// Returns [`InvoiceError::InvalidCountryCode`] if the input is not a known
    /// two- or three-letter ISO country code.
    pub fn parse<S: Into<String>>(s: S) -> Result<Self> {
        let value = s.into().trim().to_uppercase();
        let normalized = match value.len() {
            2 => IsoCountryCode::for_alpha2(&value)
                .map_err(|_| InvoiceError::InvalidCountryCode(value.clone()))?
                .alpha3()
                .to_string(),
            3 => IsoCountryCode::for_alpha3(&value)
                .map_err(|_| InvoiceError::InvalidCountryCode(value.clone()))?
                .alpha3()
                .to_string(),
            _ => return Err(InvoiceError::InvalidCountryCode(value)),
        };
        Ok(Self(normalized))
    }

    /// Returns the normalized upper-case ISO alpha-3 code.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub(crate) fn alpha2(&self) -> String {
        IsoCountryCode::for_alpha3(self.as_str())
            .expect("validated country code")
            .alpha2()
            .to_string()
    }
}

impl AsRef<str> for CountryCode {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for CountryCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for CountryCode {
    type Err = InvoiceError;
    fn from_str(s: &str) -> Result<Self> {
        CountryCode::parse(s)
    }
}

impl TryFrom<String> for CountryCode {
    type Error = InvoiceError;
    fn try_from(value: String) -> Result<Self> {
        CountryCode::parse(value)
    }
}

impl TryFrom<&str> for CountryCode {
    type Error = InvoiceError;
    fn try_from(value: &str) -> Result<Self> {
        CountryCode::parse(value)
    }
}

/// Currency code wrapper with ISO validation.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct CurrencyCode(String);

impl CurrencyCode {
    /// Parses an ISO 4217 currency code (case-insensitive, trimmed) and stores it upper-cased.
    ///
    /// # Errors
    /// Returns [`InvoiceError::InvalidCurrencyCode`] if the input is not a known ISO 4217 code.
    pub fn parse<S: Into<String>>(s: S) -> Result<Self> {
        let value = s.into().trim().to_uppercase();
        IsoCurrency::from_code(&value)
            .ok_or_else(|| InvoiceError::InvalidCurrencyCode(value.clone()))?;
        Ok(Self(value))
    }

    /// Returns the upper-case ISO 4217 code, for example `"SAR"`.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for CurrencyCode {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for CurrencyCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for CurrencyCode {
    type Err = InvoiceError;
    fn from_str(s: &str) -> Result<Self> {
        CurrencyCode::parse(s)
    }
}

impl TryFrom<String> for CurrencyCode {
    type Error = InvoiceError;
    fn try_from(value: String) -> Result<Self> {
        CurrencyCode::parse(value)
    }
}

impl TryFrom<&str> for CurrencyCode {
    type Error = InvoiceError;
    fn try_from(value: &str) -> Result<Self> {
        CurrencyCode::parse(value)
    }
}

/// Invoice timestamp in ZATCA ISO format (UTC `YYYY-MM-DDTHH:MM:SSZ`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct InvoiceTimestamp(String);

impl InvoiceTimestamp {
    /// Parses a trimmed `YYYY-MM-DDTHH:MM:SSZ` UTC timestamp and stores it in canonical form.
    ///
    /// # Errors
    /// Returns [`InvoiceError::InvalidTimestamp`] if the input does not match that
    /// format or is not a real date and time.
    pub fn parse<S: Into<String>>(s: S) -> Result<Self> {
        let value = s.into().trim().to_string();
        let parsed = NaiveDateTime::parse_from_str(&value, TIMESTAMP_FORMAT)
            .map_err(|_| InvoiceError::InvalidTimestamp(value.clone()))?;
        Ok(Self(parsed.format(TIMESTAMP_FORMAT).to_string()))
    }

    /// Returns the timestamp as `YYYY-MM-DDTHH:MM:SSZ`.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub(crate) fn date_str(&self) -> &str {
        &self.0[..10]
    }

    /// Returns the `HH:MM:SSZ` clock part.
    pub(crate) fn time_str(&self) -> &str {
        &self.0[11..]
    }

    /// Returns the timestamp without the trailing `Z` (`YYYY-MM-DDTHH:MM:SS`),
    /// the form used by the XAdES `SigningTime` element.
    pub(crate) fn xades_str(&self) -> &str {
        &self.0[..19]
    }

    /// Parses a XAdES `SigningTime` value (`YYYY-MM-DDTHH:MM:SS`, no zone suffix).
    pub(crate) fn parse_xades(value: &str) -> Result<Self> {
        let value = value.trim();
        let parsed = NaiveDateTime::parse_from_str(value, XADES_FORMAT)
            .map_err(|_| InvoiceError::InvalidTimestamp(value.to_owned()))?;
        Ok(Self::from_naive_utc(parsed))
    }

    /// Wraps a UTC wall-clock value, truncating sub-second precision.
    pub(crate) fn from_naive_utc(value: NaiveDateTime) -> Self {
        Self(value.format(TIMESTAMP_FORMAT).to_string())
    }
}

impl AsRef<str> for InvoiceTimestamp {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for InvoiceTimestamp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for InvoiceTimestamp {
    type Err = InvoiceError;
    fn from_str(s: &str) -> Result<Self> {
        InvoiceTimestamp::parse(s)
    }
}

impl TryFrom<String> for InvoiceTimestamp {
    type Error = InvoiceError;
    fn try_from(value: String) -> Result<Self> {
        InvoiceTimestamp::parse(value)
    }
}

impl TryFrom<&str> for InvoiceTimestamp {
    type Error = InvoiceError;
    fn try_from(value: &str) -> Result<Self> {
        InvoiceTimestamp::parse(value)
    }
}

/// Riyadh is three hours ahead of UTC all year.
const RIYADH_OFFSET: chrono::Duration = chrono::Duration::hours(3);

/// Issue time of an invoice, stated in Riyadh time or in UTC.
///
/// `cbc:IssueDate` and `cbc:IssueTime` state the same clock, so between 00:00 and 03:00
/// in Riyadh an issue time in UTC has the date of the day before. At the end of a month,
/// that date is in another tax period. Riyadh time avoids this.
///
/// Pass it to [`InvoiceBuilder::issue_datetime`]. With the `chrono` feature, a
/// `chrono::DateTime` in any time zone converts to Riyadh time via `From`. An
/// [`InvoiceTimestamp`] converts too, and stays in UTC.
///
/// [`InvoiceData::issue_datetime`] returns it, so a new invoice can state the same date and
/// time. Two values are equal if they state the same moment on the same clock; compare
/// [`utc`](Self::utc) to compare only the moment.
///
/// # Examples
/// ```rust
/// use fatoora_core::invoice::IssueTimestamp;
///
/// let riyadh: IssueTimestamp = "2026-03-01T00:30:00".parse()?;
/// assert_eq!(riyadh.to_string(), "2026-03-01T00:30:00+03:00");
/// assert_eq!(riyadh.utc().as_str(), "2026-02-28T21:30:00Z");
/// # Ok::<(), fatoora_core::invoice::InvoiceError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct IssueTimestamp {
    utc: InvoiceTimestamp,
    /// The date and time as written on the invoice, if `utc` does not already say it.
    written: Option<(InvoiceDate, InvoiceTime)>,
}

impl IssueTimestamp {
    /// Parses a trimmed `YYYY-MM-DDTHH:MM:SS` time in Riyadh, or `YYYY-MM-DDTHH:MM:SSZ` in UTC.
    /// A time in Riyadh can also end with its offset, `+03:00`. No other offset is accepted.
    ///
    /// # Errors
    /// Returns [`InvoiceError::InvalidTimestamp`] if the input matches neither format or
    /// is not a real date and time.
    pub fn parse<S: Into<String>>(s: S) -> Result<Self> {
        let value = s.into();
        let value = value.trim();
        if value.ends_with('Z') {
            return InvoiceTimestamp::parse(value).map(Self::from);
        }
        let clock = value.strip_suffix("+03:00").unwrap_or(value);
        NaiveDateTime::parse_from_str(clock, XADES_FORMAT)
            .ok()
            .and_then(Self::from_riyadh)
            .ok_or_else(|| InvoiceError::InvalidTimestamp(value.to_owned()))
    }

    /// Returns the same moment in UTC.
    pub fn utc(&self) -> &InvoiceTimestamp {
        &self.utc
    }

    /// Wraps a Riyadh wall-clock value, truncating sub-second precision.
    fn from_riyadh(value: NaiveDateTime) -> Option<Self> {
        let utc = value.checked_sub_signed(RIYADH_OFFSET)?;
        Some(Self {
            utc: InvoiceTimestamp::from_naive_utc(utc),
            written: Some((
                InvoiceDate(value.format(DATE_FORMAT).to_string()),
                InvoiceTime(value.format("%H:%M:%S").to_string()),
            )),
        })
    }

    /// The date and time of an existing invoice, exactly as written there, and their moment.
    pub(crate) fn from_written(
        utc: InvoiceTimestamp,
        date: InvoiceDate,
        time: InvoiceTime,
    ) -> Self {
        let in_utc = date.as_str() == utc.date_str() && time.as_str() == utc.time_str();
        Self {
            utc,
            written: (!in_utc).then_some((date, time)),
        }
    }

    fn date(&self) -> InvoiceDate {
        match &self.written {
            Some((date, _)) => date.clone(),
            None => InvoiceDate(self.utc.date_str().to_owned()),
        }
    }

    fn time(&self) -> InvoiceTime {
        match &self.written {
            Some((_, time)) => time.clone(),
            None => InvoiceTime(self.utc.time_str().to_owned()),
        }
    }
}

impl std::fmt::Display for IssueTimestamp {
    /// Formats as RFC 3339, with the offset of the clock that the invoice uses:
    /// `2026-03-01T00:30:00+03:00` in Riyadh time, or `2026-02-28T21:30:00Z` in UTC.
    /// [`parse`](IssueTimestamp::parse) reads both.
    ///
    /// The time `24:00:00` is formatted as 00:00:00 on the next day.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let riyadh = NaiveDateTime::parse_from_str(self.utc.as_str(), TIMESTAMP_FORMAT)
            .ok()
            .and_then(|utc| utc.checked_add_signed(RIYADH_OFFSET));
        match (&self.written, riyadh) {
            (Some((_, time)), Some(riyadh)) if !time.as_str().ends_with('Z') => {
                write!(f, "{}+03:00", riyadh.format(XADES_FORMAT))
            }
            _ => f.write_str(self.utc.as_str()),
        }
    }
}

impl From<InvoiceTimestamp> for IssueTimestamp {
    /// Keeps the time in UTC.
    fn from(utc: InvoiceTimestamp) -> Self {
        Self { utc, written: None }
    }
}

impl FromStr for IssueTimestamp {
    type Err = InvoiceError;
    fn from_str(s: &str) -> Result<Self> {
        IssueTimestamp::parse(s)
    }
}

impl TryFrom<String> for IssueTimestamp {
    type Error = InvoiceError;
    fn try_from(value: String) -> Result<Self> {
        IssueTimestamp::parse(value)
    }
}

impl TryFrom<&str> for IssueTimestamp {
    type Error = InvoiceError;
    fn try_from(value: &str) -> Result<Self> {
        IssueTimestamp::parse(value)
    }
}

/// Invoice date in `YYYY-MM-DD` format.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct InvoiceDate(String);

impl InvoiceDate {
    /// Parses a trimmed `YYYY-MM-DD` calendar date and stores it in canonical form.
    ///
    /// # Errors
    /// Returns [`InvoiceError::InvalidIssueDate`] if the input does not match that
    /// format or is not a real calendar date.
    pub fn parse<S: Into<String>>(s: S) -> Result<Self> {
        let value = s.into().trim().to_string();
        let parsed = NaiveDate::parse_from_str(&value, DATE_FORMAT)
            .map_err(|_| InvoiceError::InvalidIssueDate(value.clone()))?;
        Ok(Self(parsed.format(DATE_FORMAT).to_string()))
    }

    /// Returns the date as `YYYY-MM-DD`.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for InvoiceDate {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for InvoiceDate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for InvoiceDate {
    type Err = InvoiceError;
    fn from_str(s: &str) -> Result<Self> {
        InvoiceDate::parse(s)
    }
}

impl TryFrom<String> for InvoiceDate {
    type Error = InvoiceError;
    fn try_from(value: String) -> Result<Self> {
        InvoiceDate::parse(value)
    }
}

impl TryFrom<&str> for InvoiceDate {
    type Error = InvoiceError;
    fn try_from(value: &str) -> Result<Self> {
        InvoiceDate::parse(value)
    }
}

/// Invoice/reference time in `HH:MM:SS` (AST) or `HH:MM:SSZ` (UTC) format.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct InvoiceTime(String);
impl InvoiceTime {
    /// Parses a trimmed `HH:MM:SS` time with an optional trailing `Z` (UTC), which is preserved.
    ///
    /// Exactly eight clock characters are required; `24:00:00` is also accepted.
    ///
    /// # Errors
    /// Returns [`InvoiceError::InvalidTimestamp`] if the clock part is not a valid
    /// two-digit `HH:MM:SS` time.
    pub fn parse(value: impl Into<String>) -> Result<Self> {
        let value = value.into().trim().to_owned();
        let clock = value.strip_suffix('Z').unwrap_or(&value);
        if clock == "24:00:00" {
            return Ok(Self(value));
        }
        let time = chrono::NaiveTime::parse_from_str(clock, "%H:%M:%S")
            .map_err(|_| InvoiceError::InvalidTimestamp(value.clone()))?;
        if clock.len() != 8 {
            return Err(InvoiceError::InvalidTimestamp(value));
        }
        let suffix = if value.ends_with('Z') { "Z" } else { "" };
        Ok(Self(format!("{}{suffix}", time.format("%H:%M:%S"))))
    }
    /// Returns the time as `HH:MM:SS` or `HH:MM:SSZ`, matching the parsed input.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for InvoiceTime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl AsRef<str> for InvoiceTime {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl FromStr for InvoiceTime {
    type Err = InvoiceError;
    fn from_str(s: &str) -> Result<Self> {
        InvoiceTime::parse(s)
    }
}

impl TryFrom<String> for InvoiceTime {
    type Error = InvoiceError;
    fn try_from(value: String) -> Result<Self> {
        InvoiceTime::parse(value)
    }
}

impl TryFrom<&str> for InvoiceTime {
    type Error = InvoiceError;
    fn try_from(value: &str) -> Result<Self> {
        InvoiceTime::parse(value)
    }
}

/// Format used by [`InvoiceTimestamp::parse`] and its chrono conversion.
const TIMESTAMP_FORMAT: &str = "%Y-%m-%dT%H:%M:%SZ";
/// Format of the XAdES `SigningTime` element (no zone suffix).
const XADES_FORMAT: &str = "%Y-%m-%dT%H:%M:%S";
/// Format used by [`InvoiceDate::parse`] and its chrono conversion.
const DATE_FORMAT: &str = "%Y-%m-%d";

#[cfg(feature = "chrono")]
impl From<chrono::DateTime<chrono::Utc>> for InvoiceTimestamp {
    /// Format as `YYYY-MM-DDTHH:MM:SSZ`, truncating sub-second precision.
    fn from(value: chrono::DateTime<chrono::Utc>) -> Self {
        Self::from_naive_utc(value.naive_utc())
    }
}

#[cfg(feature = "chrono")]
impl<Tz: chrono::TimeZone> From<chrono::DateTime<Tz>> for IssueTimestamp {
    /// Convert to Riyadh time, truncating sub-second precision.
    fn from(value: chrono::DateTime<Tz>) -> Self {
        let utc = value.naive_utc();
        // Only the last three hours that chrono can represent have no Riyadh time.
        utc.checked_add_signed(RIYADH_OFFSET)
            .and_then(Self::from_riyadh)
            .unwrap_or_else(|| InvoiceTimestamp::from_naive_utc(utc).into())
    }
}

#[cfg(feature = "chrono")]
impl From<NaiveDate> for InvoiceDate {
    /// Format as `YYYY-MM-DD`.
    fn from(value: NaiveDate) -> Self {
        Self(value.format(DATE_FORMAT).to_string())
    }
}

/// Builds the validation error reported for a blank identifier.
fn empty_field_error(field: InvoiceField) -> InvoiceError {
    InvoiceError::Validation(ValidationError::new(vec![ValidationIssue::new(
        field,
        ValidationKind::Empty,
        None,
    )]))
}

/// Invoice UUID (`cbc:UUID`).
///
/// Accepts any input that is non-empty after trimming surrounding whitespace;
/// the stored value is trimmed. Pass it to [`InvoiceBuilder::uuid`] and
/// [`OriginalInvoiceRef::with_uuid`].
///
/// # Examples
/// ```rust
/// use fatoora_core::invoice::InvoiceUuid;
///
/// let uuid = InvoiceUuid::parse("8e6000cf-1a98-4174-b3e7-b5d5954bc10d")?;
/// assert_eq!(uuid.as_str(), "8e6000cf-1a98-4174-b3e7-b5d5954bc10d");
/// assert!(InvoiceUuid::parse("  ").is_err());
/// # Ok::<(), fatoora_core::invoice::InvoiceError>(())
/// ```
///
/// # Errors
/// [`InvoiceUuid::parse`] returns [`InvoiceError::Validation`] with an
/// [`InvoiceField::Uuid`] / [`ValidationKind::Empty`] issue for blank input.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct InvoiceUuid(String);

impl InvoiceUuid {
    /// Trims the input and wraps it; the UUID syntax itself is not checked.
    ///
    /// # Errors
    /// Returns [`InvoiceError::Validation`] with an [`InvoiceField::Uuid`] /
    /// [`ValidationKind::Empty`] issue if the input is blank.
    pub fn parse<S: Into<String>>(s: S) -> Result<Self> {
        let value = s.into().trim().to_string();
        if value.is_empty() {
            return Err(empty_field_error(InvoiceField::Uuid));
        }
        Ok(Self(value))
    }

    /// Returns the trimmed UUID string.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for InvoiceUuid {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for InvoiceUuid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for InvoiceUuid {
    type Err = InvoiceError;
    fn from_str(s: &str) -> Result<Self> {
        InvoiceUuid::parse(s)
    }
}

impl TryFrom<String> for InvoiceUuid {
    type Error = InvoiceError;
    fn try_from(value: String) -> Result<Self> {
        InvoiceUuid::parse(value)
    }
}

impl TryFrom<&str> for InvoiceUuid {
    type Error = InvoiceError;
    fn try_from(value: &str) -> Result<Self> {
        InvoiceUuid::parse(value)
    }
}

#[cfg(feature = "uuid")]
impl From<uuid::Uuid> for InvoiceUuid {
    /// Format as the lowercase hyphenated form, e.g. `8e6000cf-1a98-4174-b3e7-b5d5954bc10d`.
    fn from(value: uuid::Uuid) -> Self {
        Self(value.hyphenated().to_string())
    }
}

/// An invoice hash in its Base64 text form.
///
/// Two different things use this type:
///
/// - The hash of an invoice, as [`compute_invoice_hash`] returns it: 44 characters,
///   the Base64 of a 32-byte SHA-256 digest.
/// - The previous invoice hash (the `PIH` additional document reference), for
///   [`InvoiceBuilder::previous_invoice_hash`]. It is the hash of the invoice issued
///   before this one, copied unchanged. The first invoice of a device has no
///   predecessor and carries a fixed value of 88 characters instead, the Base64 of
///   the *hexadecimal* SHA-256 of `"0"`.
///
/// [`InvoiceHash::parse`] accepts any text that is not blank, so that existing
/// documents can be read. A value that is not a hash is only reported later, by the
/// `PIH_FORMAT` check of [`Validator::validate_zatca`](validation::Validator::validate_zatca).
/// [`ChainPosition::after`] refuses it at once.
///
/// # Examples
/// ```rust
/// use fatoora_core::invoice::InvoiceHash;
///
/// let first = "NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==";
/// assert_eq!(InvoiceHash::parse(first)?.as_str(), first);
/// assert!(InvoiceHash::parse("").is_err());
/// # Ok::<(), fatoora_core::invoice::InvoiceError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct InvoiceHash(String);

impl InvoiceHash {
    /// Trims the input and wraps it; the Base64 encoding is not checked.
    ///
    /// The [`FromStr`] and [`TryFrom`] conversions do the same.
    ///
    /// # Errors
    /// Returns [`InvoiceError::Validation`] with an [`InvoiceField::PreviousInvoiceHash`] /
    /// [`ValidationKind::Empty`] issue if the input is blank.
    pub fn parse<S: Into<String>>(s: S) -> Result<Self> {
        let value = s.into().trim().to_string();
        if value.is_empty() {
            return Err(empty_field_error(InvoiceField::PreviousInvoiceHash));
        }
        Ok(Self(value))
    }

    /// Returns the trimmed hash string.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for InvoiceHash {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for InvoiceHash {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for InvoiceHash {
    type Err = InvoiceError;
    fn from_str(s: &str) -> Result<Self> {
        InvoiceHash::parse(s)
    }
}

impl TryFrom<String> for InvoiceHash {
    type Error = InvoiceError;
    fn try_from(value: String) -> Result<Self> {
        InvoiceHash::parse(value)
    }
}

impl TryFrom<&str> for InvoiceHash {
    type Error = InvoiceError;
    fn try_from(value: &str) -> Result<Self> {
        InvoiceHash::parse(value)
    }
}

/// Compute the ZATCA invoice hash of an XML invoice, signed or not.
///
/// The hash is the Base64 SHA-256 digest of the invoice without its `UBLExtensions`,
/// `cac:Signature` and QR document reference, in Canonical XML 1.1. It is the value that
/// is signed into the invoice, and the value that the next invoice carries as its
/// previous invoice hash ([`InvoiceBuilder::previous_invoice_hash`]).
///
/// It is not a checksum of the file. Signing the XML, adding its QR code or replacing its
/// signature does not change this hash, so it cannot tell two signed versions of one
/// invoice apart. Changing any other element does change the hash, even if only the
/// whitespace between elements changes.
///
/// This function does not check the signature or compare the result with the hash inside
/// the invoice. [`SignedInvoice::from_xml`] does both.
///
/// # Examples
/// ```rust
/// use fatoora_core::invoice::compute_invoice_hash;
///
/// let xml = include_str!("../tests/fixtures/invoices/sample-simplified-invoice.xml");
/// let hash = compute_invoice_hash(xml)?;
/// assert_eq!(hash.as_str().len(), 44);
/// # Ok::<(), fatoora_core::invoice::sign::SigningError>(())
/// ```
///
/// # Errors
/// Returns [`sign::SigningError::Xml`] if the XML cannot be parsed or
/// canonicalised.
pub fn compute_invoice_hash(xml: &str) -> std::result::Result<InvoiceHash, sign::SigningError> {
    sign::invoice_hash_base64_from_xml(xml).map(InvoiceHash)
}

// COMPAT(1.0): callers of 0.8 use `hash_xml`; remove it and `former_names_return_the_same_values`.
/// The former name of [`compute_invoice_hash`].
///
/// # Errors
/// The same as [`compute_invoice_hash`].
#[deprecated(since = "0.9.0", note = "renamed to `compute_invoice_hash`")]
pub fn hash_xml(xml: &str) -> std::result::Result<InvoiceHash, sign::SigningError> {
    compute_invoice_hash(xml)
}

/// Postal address for parties.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Address {
    /// Province or region, serialized as UBL `cbc:CountrySubentity`.
    #[serde(default)]
    province: Option<String>,
    /// Country; serialized as its ISO alpha-2 code in `cac:Country/cbc:IdentificationCode`.
    country_code: CountryCode,
    /// City name (`cbc:CityName`); omitted from XML when empty.
    city: String,
    /// Street name (`cbc:StreetName`); omitted from XML when empty.
    street: String,
    /// Additional street name (`cbc:AdditionalStreetName`).
    additional_street: Option<String>,
    /// Building number (`cbc:BuildingNumber`); omitted from XML when empty.
    building_number: String,
    /// Additional (plot) number, serialized as `cbc:PlotIdentification`.
    additional_number: Option<String>,
    /// Postal code (`cbc:PostalZone`); omitted from XML when empty.
    postal_code: String, //fix 5 digits if country is KSA
    /// City district, serialized as UBL `cbc:CitySubdivisionName`.
    district: Option<String>,
}

impl Address {
    /// Creates an address from its required parts: country, city, street,
    /// building number and postal code.
    ///
    /// Set the optional parts with [`with_province`](Self::with_province),
    /// [`with_additional_street`](Self::with_additional_street),
    /// [`with_additional_number`](Self::with_additional_number) and
    /// [`with_district`](Self::with_district). Content is checked when the
    /// invoice is built, not here.
    ///
    /// # Examples
    /// ```rust
    /// use fatoora_core::invoice::Address;
    ///
    /// let address = Address::new("SA".parse()?, "Riyadh", "King Fahd", "1234", "12222")
    ///     .with_additional_number("5678")
    ///     .with_district("Al Olaya");
    /// assert_eq!(address.city(), "Riyadh");
    /// assert_eq!(address.district(), Some("Al Olaya"));
    /// # Ok::<(), fatoora_core::invoice::InvoiceError>(())
    /// ```
    pub fn new(
        country_code: CountryCode,
        city: impl Into<String>,
        street: impl Into<String>,
        building_number: impl Into<String>,
        postal_code: impl Into<String>,
    ) -> Self {
        Self {
            province: None,
            country_code,
            city: city.into(),
            street: street.into(),
            additional_street: None,
            building_number: building_number.into(),
            additional_number: None,
            postal_code: postal_code.into(),
            district: None,
        }
    }

    /// Sets the province or region (`cbc:CountrySubentity`).
    pub fn with_province(mut self, value: impl Into<String>) -> Self {
        self.province = Some(value.into());
        self
    }

    /// Sets the additional street name (`cbc:AdditionalStreetName`).
    pub fn with_additional_street(mut self, value: impl Into<String>) -> Self {
        self.additional_street = Some(value.into());
        self
    }

    /// Sets the additional (plot) number (`cbc:PlotIdentification`).
    pub fn with_additional_number(mut self, value: impl Into<String>) -> Self {
        self.additional_number = Some(value.into());
        self
    }

    /// Sets the city district (`cbc:CitySubdivisionName`).
    pub fn with_district(mut self, value: impl Into<String>) -> Self {
        self.district = Some(value.into());
        self
    }

    /// Returns the province or region, if set.
    pub fn province(&self) -> Option<&str> {
        self.province.as_deref()
    }
    /// Returns the country code.
    pub fn country_code(&self) -> &CountryCode {
        &self.country_code
    }

    /// Returns the city name.
    pub fn city(&self) -> &str {
        &self.city
    }

    /// Returns the street name.
    pub fn street(&self) -> &str {
        &self.street
    }

    /// Returns the additional street name, if set.
    pub fn additional_street(&self) -> Option<&str> {
        self.additional_street.as_deref()
    }

    /// Returns the building number.
    pub fn building_number(&self) -> &str {
        &self.building_number
    }

    /// Returns the additional (plot) number, if set.
    pub fn additional_number(&self) -> Option<&str> {
        self.additional_number.as_deref()
    }

    /// Returns the postal code.
    pub fn postal_code(&self) -> &str {
        &self.postal_code
    }

    /// Returns the city district, if set.
    pub fn district(&self) -> Option<&str> {
        self.district.as_deref()
    }
}

/// VAT identifier wrapper with validation helpers.
///
/// # Examples
/// ```rust
/// use fatoora_core::invoice::{VatId, InvoiceError};
///
/// let vat = VatId::parse("399999999900003")?;
/// assert_eq!(vat.as_str(), "399999999900003");
/// # Ok::<(), InvoiceError>(())
/// ```
///
/// # Errors
/// Returns [`InvoiceError::InvalidVatFormat`] if the input is empty.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct VatId(String);
impl VatId {
    /// Trims the input and wraps it. Only emptiness is checked; the KSA 15-digit
    /// format is enforced later by XML business-rule validation.
    ///
    /// # Errors
    /// Returns [`InvoiceError::InvalidVatFormat`] if the input is blank.
    pub fn parse<S: Into<String>>(s: S) -> Result<Self> {
        let s = s.into().trim().to_string();
        if s.is_empty() {
            return Err(InvoiceError::InvalidVatFormat);
        }
        // TODO: tighten validation (e.g., KSA = 15 digits)
        Ok(VatId(s))
    }
    /// Returns the trimmed VAT registration number.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
impl AsRef<str> for VatId {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for VatId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl FromStr for VatId {
    type Err = InvoiceError;
    fn from_str(s: &str) -> Result<Self> {
        VatId::parse(s)
    }
}
impl TryFrom<String> for VatId {
    type Error = InvoiceError;
    fn try_from(value: String) -> Result<Self> {
        VatId::parse(value)
    }
}
impl TryFrom<&str> for VatId {
    type Error = InvoiceError;
    fn try_from(value: &str) -> Result<Self> {
        VatId::parse(value)
    }
}

/// Additional party identifier.
///
/// # Examples
/// ```rust
/// use fatoora_core::invoice::OtherId;
///
/// let id = OtherId::with_scheme("7003339333", "CRN");
/// assert_eq!(id.as_str(), "7003339333");
/// assert_eq!(id.scheme_id(), Some("CRN"));
/// ```
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct OtherId {
    value: String,
    scheme_id: Option<String>,
}
impl OtherId {
    /// Creates an identifier without a scheme ID.
    pub fn new<S: Into<String>>(value: S) -> Self {
        OtherId {
            value: value.into(),
            scheme_id: None,
        }
    }

    /// Creates an identifier with a scheme ID such as `"CRN"` or `"NAT"` (`schemeID` attribute).
    pub fn with_scheme<V: Into<String>, S: Into<String>>(value: V, scheme_id: S) -> Self {
        OtherId {
            value: value.into(),
            scheme_id: Some(scheme_id.into()),
        }
    }

    /// Returns the identifier value (without the scheme).
    pub fn as_str(&self) -> &str {
        &self.value
    }

    /// Returns the scheme ID, if one was given.
    pub fn scheme_id(&self) -> Option<&str> {
        self.scheme_id.as_deref()
    }

    /// Whether the value, or a scheme that is set, is blank.
    pub(crate) fn is_blank(&self) -> bool {
        self.value.trim().is_empty() || self.scheme_id().is_some_and(|id| id.trim().is_empty())
    }
}
impl AsRef<str> for OtherId {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

/// Formats only the identifier value; the scheme ID is omitted (see [`OtherId::scheme_id`]).
impl std::fmt::Display for OtherId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Invoice note with language metadata.
///
/// # Examples
/// ```rust
/// use fatoora_core::invoice::InvoiceNote;
///
/// let note = InvoiceNote::new("en", "Thank you");
/// assert_eq!(note.language(), "en");
/// assert_eq!(note.text(), "Thank you");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct InvoiceNote {
    #[serde(default)]
    language_omitted: bool,
    language: String,
    text: String,
}

impl InvoiceNote {
    /// Creates a note with no `languageID` attribute.
    ///
    /// [`language`](Self::language) still reports `"en"`, but [`language_id`](Self::language_id)
    /// returns `None` and no attribute is emitted in XML.
    pub fn without_language(text: impl Into<String>) -> Self {
        Self {
            language_omitted: true,
            language: "en".into(),
            text: text.into(),
        }
    }
    /// Returns the language emitted as the `languageID` attribute, or `None` for notes
    /// created with [`without_language`](Self::without_language).
    pub fn language_id(&self) -> Option<&str> {
        (!self.language_omitted).then_some(self.language.as_str())
    }

    /// Creates a note with an explicit language code (for example `"en"` or `"ar"`).
    pub fn new(language: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            language_omitted: false,
            language: language.into(),
            text: text.into(),
        }
    }

    /// Returns the note language, defaulting to `"en"` when none was given.
    pub fn language(&self) -> &str {
        &self.language
    }

    /// Returns the note text.
    pub fn text(&self) -> &str {
        &self.text
    }
}

// Marker roles
/// Sealed marker trait for party role types.
pub trait PartyRole: party_role::Sealed {}

mod party_role {
    pub trait Sealed {}
    impl Sealed for super::SellerRole {}
    impl Sealed for super::BuyerRole {}
}

/// Seller role marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct SellerRole;
impl PartyRole for SellerRole {}
/// Buyer role marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct BuyerRole;
impl PartyRole for BuyerRole {}

/// Party wrapper with role-specific typing.
///
/// # Examples
/// ```rust
/// use fatoora_core::invoice::{Address, OtherId, Seller, VatId};
///
/// let seller = Seller::new(
///     "Acme Inc",
///     Address::new("SA".parse()?, "Riyadh", "King Fahd", "1234", "12222")
///         .with_additional_number("5678"),
///     "399999999900003".parse()?, // VAT number
///     Some(OtherId::with_scheme("7003339333", "CRN")),
/// );
/// assert_eq!(seller.vat_id().map(VatId::as_str), Some("399999999900003"));
/// use fatoora_core::invoice::InvoiceError;
/// # Ok::<(), InvoiceError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct Party<R: PartyRole> {
    _marker: PhantomData<R>,
    name: String,
    address: Option<Address>,
    vat_id: Option<VatId>,
    #[serde(default)]
    identifiers: Vec<OtherId>,
}

/// A seller (supplier) party; its constructor requires an address and a VAT ID.
pub type Seller = Party<SellerRole>;
/// A buyer (customer) party; its constructor accepts an optional address and VAT ID.
pub type Buyer = Party<BuyerRole>;

impl Party<SellerRole> {
    /// Create a seller party; the address and VAT ID are required.
    ///
    /// Parse the VAT ID with [`VatId::parse`] (or `str::parse`) first.
    pub fn new(
        name: impl Into<String>,
        address: Address,
        vat_id: VatId,
        other_id: Option<OtherId>,
    ) -> Self {
        Party {
            _marker: PhantomData,
            name: name.into(),
            address: Some(address),
            vat_id: Some(vat_id),
            identifiers: other_id.into_iter().collect(),
        }
    }
}

impl Party<BuyerRole> {
    /// Create a buyer party; the address, VAT ID and other identifier are optional.
    ///
    /// Identification requirements depend on the invoice type and are checked by
    /// XML business-rule validation, not here.
    pub fn new(
        name: impl Into<String>,
        address: impl Into<Option<Address>>,
        vat_id: Option<VatId>,
        other_id: Option<OtherId>,
    ) -> Self {
        Party {
            _marker: PhantomData,
            name: name.into(),
            address: address.into(),
            vat_id,
            identifiers: other_id.into_iter().collect(),
        }
    }
}

impl<R: PartyRole> Party<R> {
    /// Returns the registration name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the postal address, if any.
    pub fn address(&self) -> Option<&Address> {
        self.address.as_ref()
    }

    /// Returns the VAT registration number, if any.
    pub fn vat_id(&self) -> Option<&VatId> {
        self.vat_id.as_ref()
    }

    /// Append an identification, preserving its scheme and order.
    pub fn identifier(mut self, value: OtherId) -> Self {
        self.identifiers.push(value);
        self
    }
    /// Returns all additional identifications, in insertion order.
    pub fn identifiers(&self) -> &[OtherId] {
        &self.identifiers
    }
    /// Returns the first additional identification, if any.
    pub fn other_id(&self) -> Option<&OtherId> {
        self.identifiers.first()
    }
}

/// Invoice subtype used for tax invoices and notes.
///
/// # Examples
/// ```rust
/// use fatoora_core::invoice::{InvoiceSubType, InvoiceType};
///
/// let invoice_type = InvoiceType::Tax(InvoiceSubType::Simplified);
/// assert!(invoice_type.is_simplified());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum InvoiceSubType {
    /// Simplified (B2C) invoice, reported to ZATCA after issue.
    Simplified,
    /// Standard (B2B) invoice, cleared by ZATCA before issue.
    Standard,
}

/// Reference to an original invoice for credit/debit notes.
///
/// # Examples
/// ```rust
/// use fatoora_core::invoice::{InvoiceDate, InvoiceUuid, OriginalInvoiceRef};
///
/// let original = OriginalInvoiceRef::new("INV-ORIG")
///     .with_uuid(InvoiceUuid::parse("uuid-orig")?)
///     .with_issue_date("2024-01-01".parse()?);
/// assert_eq!(original.id(), "INV-ORIG");
/// assert_eq!(original.uuid().map(InvoiceUuid::as_str), Some("uuid-orig"));
/// assert_eq!(original.issue_date().map(InvoiceDate::as_str), Some("2024-01-01"));
/// # Ok::<(), fatoora_core::invoice::InvoiceError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct OriginalInvoiceRef {
    id: String,
    uuid: Option<InvoiceUuid>,
    issue_date: Option<InvoiceDate>,
    #[serde(default)]
    issue_time: Option<InvoiceTime>,
    #[serde(default)]
    document_type_code: Option<String>,
}

impl OriginalInvoiceRef {
    /// Sets the referenced document's issue time (`cbc:IssueTime`).
    pub fn with_issue_time(mut self, time: InvoiceTime) -> Self {
        self.issue_time = Some(time);
        self
    }
    /// Sets the referenced document's type code (`cbc:DocumentTypeCode`).
    pub fn with_document_type_code(mut self, code: impl Into<String>) -> Self {
        self.document_type_code = Some(code.into());
        self
    }
    /// Returns the referenced document's issue time, if set.
    pub fn issue_time(&self) -> Option<&InvoiceTime> {
        self.issue_time.as_ref()
    }
    /// Returns the referenced document's type code, if set.
    pub fn document_type_code(&self) -> Option<&str> {
        self.document_type_code.as_deref()
    }

    /// Creates a reference to the document with the given ID (`cbc:ID`); all other fields are unset.
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            uuid: None,
            issue_date: None,
            issue_time: None,
            document_type_code: None,
        }
    }

    /// Sets the referenced document's UUID (`cbc:UUID`).
    pub fn with_uuid(mut self, uuid: InvoiceUuid) -> Self {
        self.uuid = Some(uuid);
        self
    }

    /// Sets the referenced document's issue date (`cbc:IssueDate`).
    ///
    /// Parse a `YYYY-MM-DD` string with [`InvoiceDate::parse`], `str::parse` or
    /// `InvoiceDate::try_from`.
    pub fn with_issue_date(mut self, issue_date: InvoiceDate) -> Self {
        self.issue_date = Some(issue_date);
        self
    }

    /// Returns the referenced document's ID.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Returns the referenced document's UUID, if set.
    pub fn uuid(&self) -> Option<&InvoiceUuid> {
        self.uuid.as_ref()
    }

    /// Returns the referenced document's issue date, if set.
    pub fn issue_date(&self) -> Option<&InvoiceDate> {
        self.issue_date.as_ref()
    }
}

/// Invoice type and required metadata.
///
/// # Examples
/// ```rust
/// use fatoora_core::invoice::{InvoiceSubType, InvoiceType};
///
/// let invoice_type = InvoiceType::Prepayment(InvoiceSubType::Standard);
/// assert!(!invoice_type.is_simplified());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum InvoiceType {
    /// Tax invoice (UNTDID 1001 code `388`).
    Tax(InvoiceSubType),
    /// Prepayment invoice (code `386`).
    Prepayment(InvoiceSubType),
    /// Credit note (code `381`); supply the original-invoice reference and reason through the builder.
    CreditNote(InvoiceSubType),
    /// Debit note (code `383`); supply the original-invoice reference and reason through the builder.
    DebitNote(InvoiceSubType),
}

impl InvoiceType {
    /// Returns `true` if the subtype is [`InvoiceSubType::Simplified`].
    pub fn is_simplified(&self) -> bool {
        matches!(
            self,
            InvoiceType::Tax(InvoiceSubType::Simplified)
                | InvoiceType::Prepayment(InvoiceSubType::Simplified)
                | InvoiceType::CreditNote(InvoiceSubType::Simplified, ..)
                | InvoiceType::DebitNote(InvoiceSubType::Simplified, ..)
        )
    }
}

/// VAT category for line items.
///
/// # Examples
/// ```rust
/// use fatoora_core::invoice::VatCategory;
///
/// let cat = VatCategory::Standard;
/// assert!(matches!(cat, VatCategory::Standard));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum VatCategory {
    /// Exempt from VAT (UNCL 5305 code `E`).
    Exempt,
    /// Standard rate (code `S`).
    Standard,
    /// Zero-rated (code `Z`).
    Zero,
    /// Not subject to VAT / out of scope (code `O`).
    OutOfScope,
}
/// Independent optional exemption code and description for a tax category.
///
/// # Examples
/// ```rust
/// use fatoora_core::invoice::TaxExemption;
///
/// let exemption = TaxExemption::default()
///     .with_reason_code("VATEX-SA-29")
///     .with_reason("Financial services");
/// assert_eq!(exemption.reason_code(), Some("VATEX-SA-29"));
/// assert_eq!(exemption.reason(), Some("Financial services"));
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaxExemption {
    /// Exemption reason code (`cbc:TaxExemptionReasonCode`), for example `VATEX-SA-29`.
    reason_code: Option<String>,
    /// Free-text exemption reason (`cbc:TaxExemptionReason`).
    reason: Option<String>,
}
impl TaxExemption {
    /// Sets the exemption reason code (`cbc:TaxExemptionReasonCode`), for example `VATEX-SA-29`.
    pub fn with_reason_code(mut self, value: impl Into<String>) -> Self {
        self.reason_code = Some(value.into());
        self
    }
    /// Sets the free-text exemption reason (`cbc:TaxExemptionReason`).
    pub fn with_reason(mut self, value: impl Into<String>) -> Self {
        self.reason = Some(value.into());
        self
    }
    /// Returns the exemption reason code, if set.
    pub fn reason_code(&self) -> Option<&str> {
        self.reason_code.as_deref()
    }
    /// Returns the free-text exemption reason, if set.
    pub fn reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// A payment instruction. Absence of the collection is distinct from an invalid empty code.
///
/// # Examples
/// ```rust
/// use fatoora_core::invoice::{PaymentAccount, PaymentMeans};
///
/// let means = PaymentMeans::new("30")
///     .with_instruction_note("Returned goods")
///     .with_payee_financial_account(
///         PaymentAccount::default().with_payment_account_identifier("SA0380000000608010167519"),
///     );
/// assert_eq!(means.code(), "30");
/// assert_eq!(means.instruction_notes(), ["Returned goods"]);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaymentMeans {
    /// UNTDID 4461 payment means code (`cbc:PaymentMeansCode`), for example `10` for cash.
    payment_means_type_code: String,
    /// Instruction notes (`cbc:InstructionNote`), such as the reason for a credit or debit note.
    instruction_notes: Vec<String>,
    /// Payee account details (`cac:PayeeFinancialAccount`).
    payee_financial_account: Option<PaymentAccount>,
}
impl PaymentMeans {
    /// Creates payment means with the given UNTDID 4461 code (`cbc:PaymentMeansCode`)
    /// and no notes or account.
    pub fn new(code: impl Into<String>) -> Self {
        Self {
            payment_means_type_code: code.into(),
            instruction_notes: Vec::new(),
            payee_financial_account: None,
        }
    }
    /// Appends an instruction note (`cbc:InstructionNote`).
    pub fn with_instruction_note(mut self, value: impl Into<String>) -> Self {
        self.instruction_notes.push(value.into());
        self
    }
    /// Sets the payee financial account (`cac:PayeeFinancialAccount`).
    pub fn with_payee_financial_account(mut self, value: PaymentAccount) -> Self {
        self.payee_financial_account = Some(value);
        self
    }
    /// Returns the UNTDID 4461 payment means code.
    pub fn code(&self) -> &str {
        &self.payment_means_type_code
    }
    /// Returns the instruction notes in insertion order.
    pub fn instruction_notes(&self) -> &[String] {
        &self.instruction_notes
    }
    /// Returns the payee financial account, if set.
    pub fn payee_financial_account(&self) -> Option<&PaymentAccount> {
        self.payee_financial_account.as_ref()
    }
}
/// Payee financial account (`cac:PayeeFinancialAccount`) of a [`PaymentMeans`].
///
/// # Examples
/// ```rust
/// use fatoora_core::invoice::PaymentAccount;
///
/// let account = PaymentAccount::default()
///     .with_payment_account_identifier("SA0380000000608010167519")
///     .with_payment_terms("Net 30");
/// assert_eq!(account.payment_terms(), Some("Net 30"));
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaymentAccount {
    /// Account identifier such as an IBAN (`cbc:ID`).
    payment_account_identifier: Option<String>,
    /// Payment terms, serialized as `cbc:PaymentNote`.
    payment_terms: Option<String>,
}
impl PaymentAccount {
    /// Sets the account identifier, such as an IBAN (`cbc:ID`).
    pub fn with_payment_account_identifier(mut self, value: impl Into<String>) -> Self {
        self.payment_account_identifier = Some(value.into());
        self
    }
    /// Sets the payment terms, serialized as `cbc:PaymentNote`.
    pub fn with_payment_terms(mut self, value: impl Into<String>) -> Self {
        self.payment_terms = Some(value.into());
        self
    }
    /// Returns the account identifier, if set.
    pub fn payment_account_identifier(&self) -> Option<&str> {
        self.payment_account_identifier.as_deref()
    }
    /// Returns the payment terms, if set.
    pub fn payment_terms(&self) -> Option<&str> {
        self.payment_terms.as_deref()
    }
}

/// Supply date or supply period. Business-rule validation checks date ordering.
///
/// # Examples
/// ```rust
/// use fatoora_core::invoice::Delivery;
///
/// let delivery = Delivery::default()
///     .with_actual_date("2024-01-01".parse()?)
///     .with_latest_date("2024-01-31".parse()?);
/// assert_eq!(delivery.actual_date().map(|d| d.as_str()), Some("2024-01-01"));
/// # Ok::<(), fatoora_core::invoice::InvoiceError>(())
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Delivery {
    /// Supply date, or start of the supply period (`cbc:ActualDeliveryDate`).
    actual_date: Option<InvoiceDate>,
    /// End of the supply period (`cbc:LatestDeliveryDate`).
    latest_date: Option<InvoiceDate>,
}
impl Delivery {
    /// Sets the supply date, or start of the supply period (`cbc:ActualDeliveryDate`).
    pub fn with_actual_date(mut self, value: InvoiceDate) -> Self {
        self.actual_date = Some(value);
        self
    }
    /// Sets the end of the supply period (`cbc:LatestDeliveryDate`).
    pub fn with_latest_date(mut self, value: InvoiceDate) -> Self {
        self.latest_date = Some(value);
        self
    }
    /// Returns the supply date or start of the supply period, if set.
    pub fn actual_date(&self) -> Option<&InvoiceDate> {
        self.actual_date.as_ref()
    }
    /// Returns the end of the supply period, if set.
    pub fn latest_date(&self) -> Option<&InvoiceDate> {
        self.latest_date.as_ref()
    }
}

fn one_tax_category() -> usize {
    1
}

/// Whether an adjustment is an allowance (discount) or a charge (surcharge).
///
/// Maps to the UBL `cbc:ChargeIndicator` element: `false` for
/// [`Allowance`](Self::Allowance), `true` for [`Charge`](Self::Charge).
///
/// # Examples
/// ```rust
/// use fatoora_core::invoice::AdjustmentKind;
///
/// let kind = AdjustmentKind::from_charge_indicator(true);
/// assert_eq!(kind, AdjustmentKind::Charge);
/// assert!(kind.is_charge());
/// assert!(!AdjustmentKind::Allowance.charge_indicator());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AdjustmentKind {
    /// An allowance, which reduces the amount it applies to (`cbc:ChargeIndicator` `false`).
    Allowance,
    /// A charge, which increases the amount it applies to (`cbc:ChargeIndicator` `true`).
    Charge,
}

impl AdjustmentKind {
    /// Converts a UBL `cbc:ChargeIndicator` value: `true` is a charge, `false` an allowance.
    pub const fn from_charge_indicator(charge: bool) -> Self {
        if charge {
            Self::Charge
        } else {
            Self::Allowance
        }
    }

    /// Returns the UBL `cbc:ChargeIndicator` value: `true` for a charge, `false` for an allowance.
    pub const fn charge_indicator(self) -> bool {
        matches!(self, Self::Charge)
    }

    /// Returns `true` for [`AdjustmentKind::Charge`].
    pub const fn is_charge(self) -> bool {
        matches!(self, Self::Charge)
    }

    /// Returns `true` for [`AdjustmentKind::Allowance`].
    pub const fn is_allowance(self) -> bool {
        matches!(self, Self::Allowance)
    }

    // COMPAT(1.0): JSON saved by 0.5 has `charge` instead of `kind`; remove this function and the
    // `Repr` and `Compact` structs of `AllowanceCharge` and `LineAdjustment`, which can then derive
    // `Deserialize`, and the tests of `charge` in `tests/legacy_serde.rs`.
    /// Resolves a serialized adjustment's kind from the 0.6 `kind` field and/or
    /// the 0.5 `charge` boolean, which must agree when both are present.
    pub(crate) fn from_serialized(
        kind: Option<Self>,
        charge: Option<bool>,
    ) -> std::result::Result<Self, &'static str> {
        match (kind, charge.map(Self::from_charge_indicator)) {
            (Some(kind), Some(legacy)) if kind != legacy => {
                Err("conflicting adjustment `kind` and legacy `charge` fields")
            }
            (Some(kind), _) | (None, Some(kind)) => Ok(kind),
            (None, None) => Err("missing field `kind`"),
        }
    }
}

/// Deserializes a field that is serialized bare (not as an `Option`) into
/// `Some`, so formats with explicit options (such as RON) still round-trip.
/// An absent field falls back to `None` through `#[serde(default)]`.
pub(crate) fn deserialize_present<'de, D, T>(
    deserializer: D,
) -> std::result::Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    T::deserialize(deserializer).map(Some)
}

/// One document allowance or charge, retaining its own VAT category and reason.
///
/// Entries are read back from [`InvoiceData::adjustments`], and
/// [`InvoiceBuilder::adjustment`] adds one to another invoice. For a new discount or
/// charge, pass a [`DocumentAdjustment`] to [`InvoiceBuilder::allowance`] or
/// [`InvoiceBuilder::charge`].
///
/// # Examples
/// ```rust
/// use fatoora_core::invoice::{AdjustmentKind, AllowanceCharge, VatCategory};
///
/// let entry = AllowanceCharge::new(
///     AdjustmentKind::Charge,
///     10.into(),
///     VatCategory::Standard,
///     15.into(),
/// )
/// .with_reason("Freight")
/// .with_reason_code("FC");
/// assert!(entry.kind().is_charge());
/// assert_eq!(entry.reason(), Some("Freight"));
/// # Ok::<(), fatoora_core::invoice::InvoiceError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AllowanceCharge {
    /// Preserve an absent VAT rate for an out-of-scope adjustment.
    #[serde(default)]
    omitted_rate: bool,
    /// Base amount the percentage applies to (`cbc:BaseAmount`).
    #[serde(default)]
    base_amount: Option<Decimal>,
    /// Percentage applied to the base amount (`cbc:MultiplierFactorNumeric`).
    #[serde(default)]
    percentage: Option<Decimal>,
    /// Identical repeated VAT classifications, as used by the bundled SDK fixtures.
    /// Must be in `1..=Self::MAX_TAX_CATEGORY_COUNT` (an implementation resource limit).
    #[serde(default = "one_tax_category")]
    tax_category_count: usize,
    /// Whether this is an allowance or a charge (`cbc:ChargeIndicator`).
    kind: AdjustmentKind,
    /// Allowance or charge amount, excluding VAT (`cbc:Amount`).
    amount: Decimal,
    /// Free-text reason (`cbc:AllowanceChargeReason`).
    reason: Option<String>,
    /// Reason code (`cbc:AllowanceChargeReasonCode`).
    reason_code: Option<String>,
    /// VAT category of the allowance or charge.
    category: VatCategory,
    /// VAT rate percentage for the category.
    rate: Decimal,
    /// Exemption code and reason for exempt, zero-rated or out-of-scope categories.
    #[serde(default)]
    exemption: TaxExemption,
}

/// Deserialization shape of [`AllowanceCharge`]: accepts `kind`, or the 0.5
/// `charge` boolean, and otherwise mirrors the struct's field attributes.
#[derive(Deserialize)]
#[serde(rename = "AllowanceCharge")]
struct AllowanceChargeRepr {
    #[serde(default)]
    omitted_rate: bool,
    #[serde(default)]
    base_amount: Option<Decimal>,
    #[serde(default)]
    percentage: Option<Decimal>,
    #[serde(default = "one_tax_category")]
    tax_category_count: usize,
    #[serde(default, deserialize_with = "deserialize_present")]
    kind: Option<AdjustmentKind>,
    #[serde(default, deserialize_with = "deserialize_present")]
    charge: Option<bool>,
    amount: Decimal,
    reason: Option<String>,
    reason_code: Option<String>,
    category: VatCategory,
    rate: Decimal,
    #[serde(default)]
    exemption: TaxExemption,
}

/// Exact serialized shape of [`AllowanceCharge`], used by compact formats
/// (such as bincode) that read fields by position and can't skip a legacy one.
#[derive(Deserialize)]
#[serde(rename = "AllowanceCharge")]
struct AllowanceChargeCompact {
    #[serde(default)]
    omitted_rate: bool,
    #[serde(default)]
    base_amount: Option<Decimal>,
    #[serde(default)]
    percentage: Option<Decimal>,
    #[serde(default = "one_tax_category")]
    tax_category_count: usize,
    kind: AdjustmentKind,
    amount: Decimal,
    reason: Option<String>,
    reason_code: Option<String>,
    category: VatCategory,
    rate: Decimal,
    #[serde(default)]
    exemption: TaxExemption,
}

impl<'de> Deserialize<'de> for AllowanceCharge {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        if !deserializer.is_human_readable() {
            let c = AllowanceChargeCompact::deserialize(deserializer)?;
            return Ok(Self {
                omitted_rate: c.omitted_rate,
                base_amount: c.base_amount,
                percentage: c.percentage,
                tax_category_count: c.tax_category_count,
                kind: c.kind,
                amount: c.amount,
                reason: c.reason,
                reason_code: c.reason_code,
                category: c.category,
                rate: c.rate,
                exemption: c.exemption,
            });
        }
        AllowanceChargeRepr::deserialize(deserializer)?
            .try_into()
            .map_err(serde::de::Error::custom)
    }
}

impl TryFrom<AllowanceChargeRepr> for AllowanceCharge {
    type Error = &'static str;

    fn try_from(repr: AllowanceChargeRepr) -> std::result::Result<Self, Self::Error> {
        Ok(Self {
            omitted_rate: repr.omitted_rate,
            base_amount: repr.base_amount,
            percentage: repr.percentage,
            tax_category_count: repr.tax_category_count,
            kind: AdjustmentKind::from_serialized(repr.kind, repr.charge)?,
            amount: repr.amount,
            reason: repr.reason,
            reason_code: repr.reason_code,
            category: repr.category,
            rate: repr.rate,
            exemption: repr.exemption,
        })
    }
}

impl AllowanceCharge {
    /// Resource limit for repeated identical classifications, not a UBL or ZATCA rule.
    pub const MAX_TAX_CATEGORY_COUNT: usize = 1024;

    /// Creates an allowance or charge with its amount (excluding VAT), VAT
    /// category and rate, no reason, base amount, percentage or exemption, and
    /// one tax category.
    ///
    /// Nothing is checked here; [`InvoiceBuilder::build`] validates the entry.
    pub fn new(
        kind: AdjustmentKind,
        amount: Decimal,
        category: VatCategory,
        rate: Decimal,
    ) -> Self {
        Self {
            omitted_rate: false,
            base_amount: None,
            percentage: None,
            tax_category_count: 1,
            kind,
            amount,
            reason: None,
            reason_code: None,
            category,
            rate,
            exemption: TaxExemption::default(),
        }
    }

    /// Sets the base amount the percentage applies to (`cbc:BaseAmount`).
    pub fn with_base_amount(mut self, value: Decimal) -> Self {
        self.base_amount = Some(value);
        self
    }

    /// Sets the percentage applied to the base amount (`cbc:MultiplierFactorNumeric`).
    pub fn with_percentage(mut self, value: Decimal) -> Self {
        self.percentage = Some(value);
        self
    }

    /// Sets the free-text reason (`cbc:AllowanceChargeReason`).
    pub fn with_reason(mut self, value: impl Into<String>) -> Self {
        self.reason = Some(value.into());
        self
    }

    /// Sets the reason code (`cbc:AllowanceChargeReasonCode`).
    pub fn with_reason_code(mut self, value: impl Into<String>) -> Self {
        self.reason_code = Some(value.into());
        self
    }

    /// Sets the VAT exemption code and reason.
    pub fn with_exemption(mut self, value: TaxExemption) -> Self {
        self.exemption = value;
        self
    }

    /// Sets how many identical `cac:TaxCategory` elements are emitted (default `1`).
    ///
    /// Only for XML that repeats the element, such as some samples of ZATCA. Leave it out for a
    /// new invoice.
    ///
    /// [`InvoiceBuilder::build`] rejects a count outside
    /// `1..=`[`MAX_TAX_CATEGORY_COUNT`](Self::MAX_TAX_CATEGORY_COUNT).
    pub fn with_tax_category_count(mut self, count: usize) -> Self {
        self.tax_category_count = count;
        self
    }

    /// Omits the VAT rate (`cbc:Percent`) from XML.
    ///
    /// Only an out-of-scope adjustment with a zero rate may omit its rate;
    /// [`InvoiceBuilder::build`] rejects any other combination.
    pub fn omit_vat_rate(mut self) -> Self {
        self.omitted_rate = true;
        self
    }

    /// Returns `false` if the VAT rate (`cbc:Percent`) is omitted from XML.
    pub fn has_vat_rate(&self) -> bool {
        !self.omitted_rate
    }

    /// Returns whether this is an allowance or a charge.
    pub fn kind(&self) -> AdjustmentKind {
        self.kind
    }

    /// Returns the allowance or charge amount, excluding VAT.
    pub fn amount(&self) -> Decimal {
        self.amount
    }

    /// Returns the base amount the percentage applies to, if set.
    pub fn base_amount(&self) -> Option<Decimal> {
        self.base_amount
    }

    /// Returns the percentage applied to the base amount, if set.
    pub fn percentage(&self) -> Option<Decimal> {
        self.percentage
    }

    /// Returns the free-text reason, if set.
    pub fn reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }

    /// Returns the reason code, if set.
    pub fn reason_code(&self) -> Option<&str> {
        self.reason_code.as_deref()
    }

    /// Returns the VAT category.
    pub fn category(&self) -> VatCategory {
        self.category
    }

    /// Returns the VAT rate percentage.
    pub fn rate(&self) -> Decimal {
        self.rate
    }

    /// Returns the VAT exemption code and reason.
    pub fn exemption(&self) -> &TaxExemption {
        &self.exemption
    }

    /// Returns how many identical `cac:TaxCategory` elements are emitted.
    pub fn tax_category_count(&self) -> usize {
        self.tax_category_count
    }
}

/// Single invoice line item.
///
/// # Examples
/// ```rust
/// use fatoora_core::invoice::{LineItem, VatCategory};
///
/// let item = LineItem::new("Item", 2.into(), "PCE", 50.into(), 15.into(), VatCategory::Standard)?;
/// assert_eq!(item.total_amount(), 100.into());
/// # Ok::<(), fatoora_core::invoice::InvoiceError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LineItem {
    #[serde(default)]
    omitted_tax_amount: bool,
    #[serde(default)]
    omitted_gross_amount: bool,
    #[serde(default)]
    omitted_vat_rate: bool,
    #[serde(default)]
    price_base_quantity: Option<Decimal>,
    #[serde(default)]
    price_base_unit: Option<String>,
    #[serde(default)]
    price_discount: Option<Decimal>,
    #[serde(default)]
    gross_price: Option<Decimal>,
    #[serde(default)]
    adjustments: Vec<LineAdjustment>,
    #[serde(default)]
    seller_item_id: Option<OtherId>,
    #[serde(default)]
    buyer_item_id: Option<OtherId>,
    #[serde(default)]
    standard_item_id: Option<OtherId>,

    #[serde(default)]
    document_references: Vec<OriginalInvoiceRef>,
    #[serde(default)]
    tax_subtotals: Vec<VatBreakdown>,
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    exemption: TaxExemption,
    description: String,
    quantity: Decimal,
    unit_code: String,
    unit_price: Decimal,
    total_amount: Decimal,
    vat_rate: Decimal,
    vat_amount: Decimal,
    vat_category: VatCategory,
}

impl LineItem {
    /// Returns `false` if the line was built without an explicit VAT rate
    /// (out-of-scope lines), in which case no `cbc:Percent` is emitted.
    pub fn has_vat_rate(&self) -> bool {
        !self.omitted_vat_rate
    }
    /// Omits the line VAT rate (`cbc:Percent`) from XML.
    ///
    /// [`LineItemBuilder`] omits the rate when [`LineItemBuilder::vat_rate`] is not called
    /// for an out-of-scope line; this marks an already built line the same way.
    ///
    /// # Errors
    /// Returns [`InvoiceError::Validation`] with an [`InvoiceField::LineItemVatRate`] /
    /// [`ValidationKind::OutOfRange`] issue unless the category is
    /// [`VatCategory::OutOfScope`] and the rate is zero.
    pub fn omit_vat_rate(mut self) -> Result<Self> {
        if self.vat_category != VatCategory::OutOfScope || self.vat_rate != Decimal::ZERO {
            return Err(ValidationError::new(vec![ValidationIssue::new(
                InvoiceField::LineItemVatRate,
                ValidationKind::OutOfRange,
                None,
            )])
            .into());
        }
        self.omitted_vat_rate = true;
        Ok(self)
    }
    /// Returns `false` if the line-level `cac:TaxTotal` is omitted from XML.
    pub fn has_tax_total(&self) -> bool {
        !self.omitted_tax_amount
    }
    /// Returns `false` if the VAT-inclusive line amount (`cbc:RoundingAmount`) is omitted from XML.
    pub fn has_gross_amount(&self) -> bool {
        !self.omitted_gross_amount
    }
    /// Appends a document reference, such as a prepayment invoice settled by this line.
    pub fn document_reference(mut self, reference: OriginalInvoiceRef) -> Self {
        self.document_references.push(reference);
        self
    }
    /// Appends a supplied line-level tax subtotal (used for prepayment adjustment lines).
    ///
    /// [`InvoiceBuilder::build`] checks its VAT amount in a
    /// [prepayment line](Self::prepayment). In another line it is kept as it is, and has no
    /// effect on the totals.
    pub fn tax_subtotal(mut self, subtotal: VatBreakdown) -> Self {
        self.tax_subtotals.push(subtotal);
        self
    }
    /// Returns the line's document references, in insertion order.
    pub fn document_references(&self) -> &[OriginalInvoiceRef] {
        &self.document_references
    }
    /// A reference to an advance invoice identifies a prepayment adjustment line.
    pub fn is_prepayment_adjustment(&self) -> bool {
        self.document_references
            .iter()
            .any(|r| r.document_type_code().is_some_and(|v| v.trim() == "386"))
    }

    /// Returns the supplied line-level tax subtotals, in insertion order.
    pub fn tax_subtotals(&self) -> &[VatBreakdown] {
        &self.tax_subtotals
    }

    /// Sets the line ID (`cbc:ID`); lines without one are numbered sequentially in XML.
    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }
    /// Returns the explicit line ID, if set.
    pub fn id(&self) -> Option<&str> {
        self.id.as_deref()
    }
    /// Replaces the line's VAT exemption code and reason.
    pub fn with_exemption(mut self, exemption: TaxExemption) -> Self {
        self.exemption = exemption;
        self
    }
    /// Returns the line's VAT exemption code and reason.
    pub fn exemption(&self) -> &TaxExemption {
        &self.exemption
    }

    /// Creates a line, calculating the net amount (`quantity * unit_price`) and VAT amount.
    ///
    /// Shorthand for [`LineItem::builder`] with the corresponding setters. Use the builder for a
    /// discount, or for amounts that you calculated yourself.
    ///
    /// # Errors
    /// Returns the errors of [`LineItemBuilder::build`], for example
    /// [`InvoiceError::Validation`] for a blank description or unit code, a negative
    /// quantity or price, or a rate outside `0..=100` (or non-zero for a non-standard category).
    pub fn new(
        description: impl Into<String>,
        quantity: Decimal,
        unit_code: impl Into<String>,
        unit_price: Decimal,
        vat_rate: Decimal,
        vat_category: VatCategory,
    ) -> Result<Self> {
        Self::builder()
            .item_name(description)
            .invoiced_quantity(quantity)
            .invoiced_quantity_unit_code(unit_code)
            .item_net_price(unit_price)
            .vat_rate(vat_rate)
            .vat_category(vat_category)
            .build()
    }
    /// Creates the line that deducts an invoice for an advance payment.
    ///
    /// `reference` is that invoice. ZATCA requires its ID, issue date and issue time, and the
    /// document type code, which this sets to `386`. `paid` is the amount before VAT and the VAT
    /// that the advance invoice states.
    ///
    /// The quantity, price and totals of the line are zero, and its VAT category and rate are
    /// those of `paid`. ZATCA requires the rate here, so a rate that `paid` omits is stated as
    /// zero. If the advance invoice has more than one VAT category or rate, start
    /// with one that this invoice also sells, or ZATCA's rules give a warning such as `BR-Z-01`,
    /// and add the others with [`tax_subtotal`](Self::tax_subtotal).
    ///
    /// [`InvoiceBuilder::build`] adds up the prepaid amount, so
    /// [`InvoiceBuilder::prepaid_amount`] is not needed. It also checks the VAT of every
    /// breakdown of the line. In the standard category it must be the taxable amount times the
    /// rate, within 1% of the taxable amount, or within `1.00` if that is more, but never more
    /// than `100.00`: the advance invoice can have rounded the VAT of each of its lines. In
    /// another category it must be zero.
    ///
    /// # Errors
    /// Returns [`InvoiceError::Validation`] with an issue on
    /// [`InvoiceField::LineItemDescription`] ([`ValidationKind::Empty`]) if the description is
    /// blank, or on [`InvoiceField::LineItemVatRate`] ([`ValidationKind::OutOfRange`]) if `paid`
    /// has a rate above zero in another category than [`VatCategory::Standard`].
    ///
    /// # Examples
    /// ```rust
    /// use fatoora_core::invoice::{LineItem, OriginalInvoiceRef, VatBreakdown, VatCategory};
    ///
    /// let advance = LineItem::prepayment(
    ///     "Advance payment",
    ///     OriginalInvoiceRef::new("PRE-1001")
    ///         .with_issue_date("2026-10-25".parse()?)
    ///         .with_issue_time("09:00:00".parse()?),
    ///     VatBreakdown::new(VatCategory::Standard, 15.into(), 20.into(), 3.into())?,
    /// )?;
    /// assert!(advance.is_prepayment_adjustment());
    /// # Ok::<(), fatoora_core::invoice::InvoiceError>(())
    /// ```
    pub fn prepayment(
        description: impl Into<String>,
        reference: OriginalInvoiceRef,
        mut paid: VatBreakdown,
    ) -> Result<Self> {
        paid.omitted_rate = false;
        let line = Self::new(
            description,
            Decimal::ZERO,
            "PCE",
            Decimal::ZERO,
            paid.rate(),
            paid.category(),
        )?;
        Ok(line
            .document_reference(reference.with_document_type_code("386"))
            .tax_subtotal(paid))
    }
    // COMPAT(1.0): callers of 0.8 use `from_totals` and `try_from_parts`; remove both and
    // `deprecated_line_constructors_make_the_line_of_the_builder`.
    /// Creates a line with a supplied net total, which is checked against the calculated one.
    ///
    /// # Errors
    /// Returns the errors of [`LineItem::new`], plus [`InvoiceError::Validation`] with a
    /// [`ValidationKind::Mismatch`] issue on [`InvoiceField::LineItemTotalAmount`] if
    /// `total_amount` has more than two decimal places or differs from
    /// `quantity * unit_price` by more than `0.01`.
    #[deprecated(
        since = "0.9.0",
        note = "use `LineItem::builder` with `line_net_amount`"
    )]
    #[allow(clippy::too_many_arguments)]
    pub fn from_totals(
        description: impl Into<String>,
        quantity: Decimal,
        unit_code: impl Into<String>,
        unit_price: Decimal,
        total_amount: Decimal,
        vat_rate: Decimal,
        vat_category: VatCategory,
    ) -> Result<Self> {
        Self::builder()
            .item_name(description)
            .invoiced_quantity(quantity)
            .invoiced_quantity_unit_code(unit_code)
            .item_net_price(unit_price)
            .vat_rate(vat_rate)
            .vat_category(vat_category)
            .line_net_amount(total_amount)
            .build()
    }
    /// Creates a line with a supplied net total and VAT amount.
    ///
    /// The net total is checked against the calculated one. The VAT amount is kept as given and
    /// not compared with `total_amount * vat_rate / 100`, so swapping `vat_rate` and `vat_amount`
    /// can go unnoticed. The builder names them.
    ///
    /// # Errors
    /// Returns the errors of [`LineItem::new`], plus [`InvoiceError::Validation`] with a
    /// [`ValidationKind::Mismatch`] issue on [`InvoiceField::LineItemTotalAmount`] if
    /// `total_amount` has more than two decimal places or differs from
    /// `quantity * unit_price` by more than `0.01`, or with a
    /// [`ValidationKind::OutOfRange`] issue on [`InvoiceField::LineItemVatAmount`] if
    /// `vat_amount` is negative or has more than two decimal places, or a
    /// [`ValidationKind::Mismatch`] issue on it if it is above zero in a non-standard category.
    #[deprecated(
        since = "0.9.0",
        note = "use `LineItem::builder` with `line_net_amount` and `line_vat_amount`"
    )]
    #[allow(clippy::too_many_arguments)]
    pub fn try_from_parts(
        description: impl Into<String>,
        quantity: Decimal,
        unit_code: impl Into<String>,
        unit_price: Decimal,
        total_amount: Decimal,
        vat_rate: Decimal,
        vat_amount: Decimal,
        vat_category: VatCategory,
    ) -> Result<Self> {
        Self::builder()
            .item_name(description)
            .invoiced_quantity(quantity)
            .invoiced_quantity_unit_code(unit_code)
            .item_net_price(unit_price)
            .vat_rate(vat_rate)
            .vat_category(vat_category)
            .line_net_amount(total_amount)
            .line_vat_amount(vat_amount)
            .build()
    }
    /// Returns the item name (same as [`LineItem::item_name`]).
    pub fn description(&self) -> &str {
        &self.description
    }
    /// Returns the invoiced quantity.
    pub fn quantity(&self) -> Decimal {
        self.quantity
    }
    /// Returns the quantity unit code; empty if none was set.
    pub fn unit_code(&self) -> &str {
        &self.unit_code
    }
    /// Returns the net unit price (same as [`LineItem::item_net_price`]).
    pub fn unit_price(&self) -> Decimal {
        self.unit_price
    }
    /// Returns the line net amount, excluding VAT.
    pub fn total_amount(&self) -> Decimal {
        self.total_amount
    }
    /// Returns the VAT rate percentage (zero when the rate was omitted).
    pub fn vat_rate(&self) -> Decimal {
        self.vat_rate
    }
    /// Returns the line VAT amount.
    pub fn vat_amount(&self) -> Decimal {
        self.vat_amount
    }
    /// Returns the line amount with VAT (KSA-12, `cbc:RoundingAmount`), as the XML states it:
    /// [`total_amount`](Self::total_amount) plus [`vat_amount`](Self::vat_amount).
    ///
    /// `None` if the line leaves the amount out of the XML: see
    /// [`has_gross_amount`](Self::has_gross_amount).
    ///
    /// ```
    /// use fatoora_core::invoice::{LineItem, VatCategory};
    ///
    /// let line = LineItem::new(
    ///     "Item",
    ///     2.into(),
    ///     "PCE",
    ///     50.into(),
    ///     15.into(),
    ///     VatCategory::Standard,
    /// )?;
    /// assert_eq!(line.gross_amount(), Some(115.into()));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn gross_amount(&self) -> Option<Decimal> {
        if self.omitted_gross_amount {
            return None;
        }
        // The sum of two amounts of a line that was built or read is in range.
        self.total_amount.add(self.vat_amount).ok()
    }
    /// Returns the line VAT category.
    pub fn vat_category(&self) -> VatCategory {
        self.vat_category
    }
}

/// Core invoice data model.
///
/// Instances are produced by the builder and exposed via views.
///
/// # Examples
/// ```rust,ignore
/// use fatoora_core::invoice::InvoiceData;
///
/// let data: InvoiceData = unimplemented!();
/// # let _ = data;
/// ```
///
/// # Serialization
/// Data serialized by 0.5 or 0.6 with an aggregate document-level discount or
/// charge (`invoice_level_discount`, `invoice_level_charge`, `allowance_reason`
/// and `adjustment_vat_rate`, with no `adjustments` entries) is converted on
/// load into equivalent [`AllowanceCharge`] entries, which render the same XML.
/// Human-readable formats no longer write those fields; compact formats such as
/// bincode keep their positions so the layout stays readable by 0.6.
#[derive(Clone, PartialEq)]
pub struct InvoiceData {
    document_tax_first: bool,
    invoice_type: InvoiceType,
    id: String,
    uuid: InvoiceUuid,
    issue_datetime: IssueTimestamp,
    currency: CurrencyCode,
    tax_currency: Option<CurrencyCode>,
    tax_currency_amount: Option<Decimal>,
    previous_invoice_hash: InvoiceHash,
    invoice_counter: u64,
    notes: Vec<InvoiceNote>,
    billing_references: Vec<OriginalInvoiceRef>,
    purchase_order_id: Option<String>,
    contract_id: Option<String>,
    seller: Seller,
    buyer: Option<Buyer>,
    delivery: Option<Delivery>,
    line_items: Vec<LineItem>,
    payment_means: Vec<PaymentMeans>,
    flags: InvoiceFlags,
    adjustments: Vec<AllowanceCharge>,
}

// Manual impl: the derived one would print the whole invoice into a log.
impl std::fmt::Debug for InvoiceData {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InvoiceData")
            .field("uuid", &self.uuid)
            .finish_non_exhaustive()
    }
}

// COMPAT(1.0): 0.8 cannot load data without `vat_category`, and 0.6 cannot load bincode without the
// aggregate fields; stop writing these five fields and remove `serialize_present`. This changes the
// binary layout, so change `InvoiceDataRepr` at the same time.
/// Serialized shape of [`InvoiceData`]. The legacy aggregate fields are
/// skipped in human-readable formats and written (as the entry totals and
/// `None`) in compact formats, which read fields by position. `vat_category` is
/// only written because 0.8 and older cannot load a document without it.
#[derive(Serialize)]
#[serde(rename = "InvoiceData")]
struct InvoiceDataSer<'a> {
    issue_date_override: Option<&'a InvoiceDate>,
    issue_time_override: Option<&'a InvoiceTime>,
    document_tax_first: bool,
    invoice_type: &'a InvoiceType,
    id: &'a str,
    uuid: &'a InvoiceUuid,
    issue_datetime: &'a InvoiceTimestamp,
    currency: &'a CurrencyCode,
    tax_currency: &'a Option<CurrencyCode>,
    tax_currency_amount: &'a Option<Decimal>,
    previous_invoice_hash: &'a InvoiceHash,
    invoice_counter: u64,
    notes: &'a [InvoiceNote],
    billing_references: &'a [OriginalInvoiceRef],
    purchase_order_id: &'a Option<String>,
    contract_id: &'a Option<String>,
    seller: &'a Seller,
    buyer: &'a Option<Buyer>,
    delivery: &'a Option<Delivery>,
    line_items: &'a [LineItem],
    payment_means: &'a [PaymentMeans],
    vat_category: VatCategory,
    flags: InvoiceFlags,
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "serialize_present"
    )]
    invoice_level_charge: Option<Decimal>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "serialize_present"
    )]
    invoice_level_discount: Option<Decimal>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "serialize_present"
    )]
    adjustment_vat_rate: Option<Option<Decimal>>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "serialize_present"
    )]
    allowance_reason: Option<Option<String>>,
    adjustments: &'a [AllowanceCharge],
}

/// Serializes a field that [`InvoiceDataSer`] only emits when present as its
/// bare value, matching the 0.6 layout.
fn serialize_present<T: Serialize, S: serde::Serializer>(
    value: &Option<T>,
    serializer: S,
) -> std::result::Result<S::Ok, S::Error> {
    match value {
        Some(value) => value.serialize(serializer),
        None => serializer.serialize_none(),
    }
}

impl Serialize for InvoiceData {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        let compact = !serializer.is_human_readable();
        let total = |kind| {
            self.adjustment_total(kind)
                .map_err(serde::ser::Error::custom)
        };
        let written = self.issue_datetime.written.as_ref();
        InvoiceDataSer {
            issue_date_override: written.map(|(date, _)| date),
            issue_time_override: written.map(|(_, time)| time),
            document_tax_first: self.document_tax_first,
            invoice_type: &self.invoice_type,
            id: &self.id,
            uuid: &self.uuid,
            issue_datetime: &self.issue_datetime.utc,
            currency: &self.currency,
            tax_currency: &self.tax_currency,
            tax_currency_amount: &self.tax_currency_amount,
            previous_invoice_hash: &self.previous_invoice_hash,
            invoice_counter: self.invoice_counter,
            notes: &self.notes,
            billing_references: &self.billing_references,
            purchase_order_id: &self.purchase_order_id,
            contract_id: &self.contract_id,
            seller: &self.seller,
            buyer: &self.buyer,
            delivery: &self.delivery,
            line_items: &self.line_items,
            payment_means: &self.payment_means,
            vat_category: self.first_line_category(),
            flags: self.flags,
            invoice_level_charge: compact.then(|| total(AdjustmentKind::Charge)).transpose()?,
            invoice_level_discount: compact
                .then(|| total(AdjustmentKind::Allowance))
                .transpose()?,
            adjustment_vat_rate: compact.then_some(None),
            allowance_reason: compact.then_some(None),
            adjustments: &self.adjustments,
        }
        .serialize(serializer)
    }
}

// COMPAT(1.0): data saved by 0.5 and 0.6 has aggregate discounts and charges; stop converting them
// (`legacy_adjustments`), but refuse data that has them: serde ignores unknown fields, so the
// invoice would load without its discount. Then remove `vat_category` and `deserialize_present`, and
// the tests of old data in `legacy_serde.rs`, `legacy_serde_tests.rs` and
// `document_vat_category.rs`; keep those of round trips and getters.
/// Deserialization shape of [`InvoiceData`]: the current fields plus the 0.5/0.6
/// aggregate fields, which are converted into [`AllowanceCharge`] entries when
/// `adjustments` is empty. `vat_category` is only read for that: these fields have
/// no VAT category of their own. The field order matches the compact layout.
#[derive(Deserialize)]
#[serde(rename = "InvoiceData")]
struct InvoiceDataRepr {
    #[serde(default)]
    issue_date_override: Option<InvoiceDate>,
    #[serde(default)]
    issue_time_override: Option<InvoiceTime>,
    #[serde(default)]
    document_tax_first: bool,
    invoice_type: InvoiceType,
    id: String,
    uuid: InvoiceUuid,
    issue_datetime: InvoiceTimestamp,
    currency: CurrencyCode,
    #[serde(default)]
    tax_currency: Option<CurrencyCode>,
    #[serde(default)]
    tax_currency_amount: Option<Decimal>,
    previous_invoice_hash: InvoiceHash,
    invoice_counter: u64,
    notes: Vec<InvoiceNote>,
    billing_references: Vec<OriginalInvoiceRef>,
    #[serde(default)]
    purchase_order_id: Option<String>,
    #[serde(default)]
    contract_id: Option<String>,
    seller: Seller,
    buyer: Option<Buyer>,
    #[serde(default)]
    delivery: Option<Delivery>,
    line_items: Vec<LineItem>,
    payment_means: Vec<PaymentMeans>,
    vat_category: VatCategory,
    flags: InvoiceFlags,
    #[serde(default, deserialize_with = "deserialize_present")]
    invoice_level_charge: Option<Decimal>,
    #[serde(default, deserialize_with = "deserialize_present")]
    invoice_level_discount: Option<Decimal>,
    #[serde(default)]
    adjustment_vat_rate: Option<Decimal>,
    #[serde(default)]
    allowance_reason: Option<String>,
    #[serde(default)]
    adjustments: Vec<AllowanceCharge>,
}

impl<'de> Deserialize<'de> for InvoiceData {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        InvoiceDataRepr::deserialize(deserializer)?
            .try_into()
            .map_err(serde::de::Error::custom)
    }
}

impl TryFrom<InvoiceDataRepr> for InvoiceData {
    type Error = String;

    fn try_from(repr: InvoiceDataRepr) -> std::result::Result<Self, Self::Error> {
        let mut adjustments = repr.adjustments;
        if adjustments.is_empty() {
            adjustments = legacy_adjustments(
                &repr.line_items,
                repr.vat_category,
                repr.invoice_level_discount.unwrap_or(Decimal::ZERO),
                repr.invoice_level_charge.unwrap_or(Decimal::ZERO),
                repr.adjustment_vat_rate,
                repr.allowance_reason,
            )?;
        }
        // Without the overrides, the invoice states its time in UTC.
        let in_utc = IssueTimestamp::from(repr.issue_datetime);
        let issue_date = repr.issue_date_override.unwrap_or(in_utc.date());
        let issue_time = repr.issue_time_override.unwrap_or(in_utc.time());
        let data = Self {
            document_tax_first: repr.document_tax_first,
            invoice_type: repr.invoice_type,
            id: repr.id,
            uuid: repr.uuid,
            issue_datetime: IssueTimestamp::from_written(in_utc.utc, issue_date, issue_time),
            currency: repr.currency,
            tax_currency: repr.tax_currency,
            tax_currency_amount: repr.tax_currency_amount,
            previous_invoice_hash: repr.previous_invoice_hash,
            invoice_counter: repr.invoice_counter,
            notes: repr.notes,
            billing_references: repr.billing_references,
            purchase_order_id: repr.purchase_order_id,
            contract_id: repr.contract_id,
            seller: repr.seller,
            buyer: repr.buyer,
            delivery: repr.delivery,
            line_items: repr.line_items,
            payment_means: repr.payment_means,
            flags: repr.flags,
            adjustments,
        };
        // The totals getters rely on the entry sums being representable.
        for kind in [AdjustmentKind::Allowance, AdjustmentKind::Charge] {
            data.adjustment_total(kind)
                .map_err(|_| "document-level allowance or charge total is out of range")?;
        }
        Ok(data)
    }
}

/// Converts the 0.5/0.6 aggregate document-level discount and charge into the
/// entries the legacy totals and XML implied: a discount (emitted when non-zero
/// or when a reason is set) then a charge (when non-zero), in the single VAT
/// group of the non-prepayment lines matching `vat_category` (and
/// `adjustment_vat_rate`, if set), each with the shared reason or the legacy
/// default `"discount"`/`"charge"`.
fn legacy_adjustments(
    lines: &[LineItem],
    vat_category: VatCategory,
    discount: Decimal,
    charge: Decimal,
    adjustment_vat_rate: Option<Decimal>,
    reason: Option<String>,
) -> std::result::Result<Vec<AllowanceCharge>, String> {
    let mut entries = Vec::new();
    if discount != Decimal::ZERO || reason.is_some() {
        entries.push((AdjustmentKind::Allowance, discount, "discount"));
    }
    if charge != Decimal::ZERO {
        entries.push((AdjustmentKind::Charge, charge, "charge"));
    }
    if entries.is_empty() {
        return Ok(Vec::new());
    }
    // A reason with zero amounts never touched the totals, so 0.6 required no
    // unique VAT group: its XML took the rate from `adjustment_vat_rate` or the
    // first line in the category.
    if discount == Decimal::ZERO && charge == Decimal::ZERO {
        let written = adjustment_vat_rate.or_else(|| {
            lines
                .iter()
                .find(|line| line.vat_category == vat_category)
                .map(|line| line.vat_rate)
        });
        if let Some(rate) = written {
            return Ok(vec![
                AllowanceCharge::new(AdjustmentKind::Allowance, discount, vat_category, rate)
                    .with_reason(reason.as_deref().unwrap_or("discount")),
            ]);
        }
    }
    let mut rates: Vec<Decimal> = Vec::new();
    for line in lines {
        if !line.is_prepayment_adjustment()
            && line.vat_category == vat_category
            && adjustment_vat_rate.is_none_or(|rate| line.vat_rate == rate)
            && !rates.contains(&line.vat_rate)
        {
            rates.push(line.vat_rate);
        }
    }
    let [rate] = rates[..] else {
        let rate = adjustment_vat_rate.map_or_else(String::new, |rate| format!(" and rate {rate}"));
        return Err(format!(
            "cannot convert the legacy invoice_level_discount/invoice_level_charge: VAT category \
             {vat_category:?}{rate} matches {} VAT groups of the line items, expected exactly one",
            rates.len()
        ));
    };
    // Keep the rate's written form: the legacy XML took it from
    // `adjustment_vat_rate` or the first line in the category.
    let rate = adjustment_vat_rate
        .or_else(|| {
            lines
                .iter()
                .find(|line| line.vat_category == vat_category)
                .map(|line| line.vat_rate)
        })
        .filter(|written| *written == rate)
        .unwrap_or(rate);
    Ok(entries
        .into_iter()
        .map(|(kind, amount, default_reason)| {
            AllowanceCharge::new(kind, amount, vat_category, rate)
                .with_reason(reason.as_deref().unwrap_or(default_reason))
        })
        .collect())
}

impl InvoiceData {
    /// Returns references to original invoices (`cac:BillingReference`), in order.
    pub fn billing_references(&self) -> &[OriginalInvoiceRef] {
        &self.billing_references
    }
    /// Returns all payment means, in order.
    pub fn payment_means(&self) -> &[PaymentMeans] {
        &self.payment_means
    }
    /// Returns all invoice notes, in order.
    pub fn notes(&self) -> &[InvoiceNote] {
        &self.notes
    }
    /// Returns the purchase order reference, if set.
    pub fn purchase_order_id(&self) -> Option<&str> {
        self.purchase_order_id.as_deref()
    }
    /// Returns the contract reference, if set.
    pub fn contract_id(&self) -> Option<&str> {
        self.contract_id.as_deref()
    }

    /// Returns the first instruction note of the first payment means, if any.
    pub fn payment_instruction(&self) -> Option<&str> {
        self.payment_means
            .first()
            .and_then(|p| p.instruction_notes.first().map(String::as_str))
    }
    /// Returns the tax currency, if it differs from the document currency and was set.
    pub fn tax_currency(&self) -> Option<&CurrencyCode> {
        self.tax_currency.as_ref()
    }
    /// Returns the total VAT amount expressed in the tax currency, if set.
    pub fn tax_currency_amount(&self) -> Option<Decimal> {
        self.tax_currency_amount
    }
    /// Returns the individual document-level allowances and charges, in order.
    pub fn adjustments(&self) -> &[AllowanceCharge] {
        &self.adjustments
    }
    /// Returns the supply date or period, if set.
    pub fn delivery(&self) -> Option<&Delivery> {
        self.delivery.as_ref()
    }
    /// Returns the invoice type and subtype.
    pub fn invoice_type(&self) -> &InvoiceType {
        &self.invoice_type
    }

    /// Returns the invoice number (`cbc:ID`).
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Returns the invoice UUID (`cbc:UUID`).
    pub fn uuid(&self) -> &InvoiceUuid {
        &self.uuid
    }

    /// Returns the issue time (`cbc:IssueTime`) in its original clock representation;
    /// a missing suffix denotes AST, `Z` denotes UTC.
    ///
    /// Built invoices report the time given to the builder, in Riyadh time or UTC;
    /// parsed invoices keep the value from the XML.
    pub fn issue_time(&self) -> InvoiceTime {
        self.issue_datetime.time()
    }
    /// Returns the issue date (`cbc:IssueDate`), on the same clock as [`issue_time`](Self::issue_time).
    pub fn issue_date(&self) -> InvoiceDate {
        self.issue_datetime.date()
    }

    /// Returns the issue date and time as the invoice states them, in Riyadh time or UTC.
    ///
    /// Give a clone to [`InvoiceBuilder::issue_datetime`] to state the same date and time on
    /// another invoice. [`IssueTimestamp::utc`] is the same moment in UTC. Between 00:00 and
    /// 03:00 in Riyadh, its date is the day before.
    pub fn issue_datetime(&self) -> &IssueTimestamp {
        &self.issue_datetime
    }

    /// Returns the document currency.
    pub fn currency(&self) -> &CurrencyCode {
        &self.currency
    }

    /// Returns the previous invoice hash (PIH), Base64-encoded.
    pub fn previous_invoice_hash(&self) -> &InvoiceHash {
        &self.previous_invoice_hash
    }

    /// Returns the invoice counter value (ICV).
    pub fn invoice_counter(&self) -> u64 {
        self.invoice_counter
    }

    /// Returns the seller party.
    pub fn seller(&self) -> &Seller {
        &self.seller
    }

    /// Returns the buyer party, if any (it may be absent on simplified invoices).
    pub fn buyer(&self) -> Option<&Buyer> {
        self.buyer.as_ref()
    }

    /// Returns the line items, in order.
    pub fn line_items(&self) -> &[LineItem] {
        &self.line_items
    }

    /// Returns the code of the first payment means, or `""` if there are none.
    pub fn payment_means_code(&self) -> &str {
        self.payment_means
            .first()
            .map_or("", |p| p.payment_means_type_code.as_str())
    }

    // COMPAT(1.0): callers of 0.8 use `InvoiceData::vat_category`; remove it. `first_line_category`
    // goes with the `vat_category` field of `InvoiceDataSer`.
    /// Returns the VAT category of the first line, which says nothing about the others.
    ///
    /// An invoice has no VAT category of its own. Read [`InvoiceTotals::vat_breakdown`]
    /// for the totals of each category, or [`LineItem::vat_category`] for one line. A
    /// deserialized document without lines gives [`VatCategory::Standard`].
    #[deprecated(
        since = "0.9.0",
        note = "read `InvoiceTotals::vat_breakdown`, or `LineItem::vat_category` for one line"
    )]
    pub fn vat_category(&self) -> VatCategory {
        self.first_line_category()
    }

    fn first_line_category(&self) -> VatCategory {
        self.line_items
            .first()
            .map_or(VatCategory::Standard, LineItem::vat_category)
    }

    /// Returns the invoice transaction flags (third party, nominal, export, summary, self-billed).
    pub fn flags(&self) -> InvoiceFlags {
        self.flags
    }

    /// Returns `true` if [`InvoiceFlags::THIRD_PARTY`] is set.
    pub fn is_third_party(&self) -> bool {
        self.flags.contains(InvoiceFlags::THIRD_PARTY)
    }

    /// Returns `true` if [`InvoiceFlags::NOMINAL`] is set.
    pub fn is_nominal(&self) -> bool {
        self.flags.contains(InvoiceFlags::NOMINAL)
    }

    /// Returns `true` if [`InvoiceFlags::EXPORT`] is set.
    pub fn is_export(&self) -> bool {
        self.flags.contains(InvoiceFlags::EXPORT)
    }

    /// Returns `true` if [`InvoiceFlags::SUMMARY`] is set.
    pub fn is_summary(&self) -> bool {
        self.flags.contains(InvoiceFlags::SUMMARY)
    }

    /// Returns `true` if [`InvoiceFlags::SELF_BILLED`] is set.
    pub fn is_self_billed(&self) -> bool {
        self.flags.contains(InvoiceFlags::SELF_BILLED)
    }

    /// Returns the total of all document-level charges in
    /// [`adjustments`](Self::adjustments).
    ///
    /// # Panics
    /// Does not panic in practice: building and deserializing reject data whose
    /// entry totals overflow, so the internal `expect` is unreachable.
    pub fn invoice_level_charge(&self) -> Decimal {
        self.adjustment_total(AdjustmentKind::Charge)
            .expect("checked when the data was built or deserialized")
    }

    /// Returns the total of all document-level allowances (discounts) in
    /// [`adjustments`](Self::adjustments).
    ///
    /// # Panics
    /// Does not panic in practice: building and deserializing reject data whose
    /// entry totals overflow, so the internal `expect` is unreachable.
    pub fn invoice_level_discount(&self) -> Decimal {
        self.adjustment_total(AdjustmentKind::Allowance)
            .expect("checked when the data was built or deserialized")
    }

    /// Returns the reason shared by every document-level adjustment, or `None`
    /// if there are none, they differ, or they have no reason.
    pub fn allowance_reason(&self) -> Option<&str> {
        let first = self.adjustments.first()?.reason.as_deref();
        self.adjustments
            .iter()
            .all(|a| a.reason.as_deref() == first)
            .then_some(first)
            .flatten()
    }

    /// Sums the amounts of the document-level adjustments of one kind.
    fn adjustment_total(
        &self,
        kind: AdjustmentKind,
    ) -> std::result::Result<Decimal, crate::DecimalError> {
        self.adjustments
            .iter()
            .filter(|a| a.kind == kind)
            .try_fold(Decimal::ZERO, |sum, a| sum.add(a.amount))
    }
}
/// Computed invoice totals.
///
/// # Examples
/// ```rust,ignore
/// use fatoora_core::invoice::InvoiceTotals;
///
/// let totals: InvoiceTotals = unimplemented!();
/// let _ = totals.tax_inclusive_amount();
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InvoiceTotals {
    #[serde(default)]
    pub(crate) omitted_optional_amounts: [bool; 4],
    line_extension: Decimal,
    tax_amount: Decimal,
    allowance_total: Decimal,
    charge_total: Decimal,
    taxable_amount: Decimal,
    tax_inclusive_amount: Decimal,
    pub(crate) prepaid_amount: Decimal,
    pub(crate) payable_rounding_amount: Decimal,
    pub(crate) payable_amount: Decimal,
    groups: Vec<VatBreakdown>,
}
/// Finalized document-level VAT calculation for one category and rate.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VatBreakdown {
    #[serde(default)]
    pub(crate) exemption: TaxExemption,
    #[serde(default)]
    pub(crate) omitted_rate: bool,
    pub(crate) category: VatCategory,
    pub(crate) rate: Decimal,
    pub(crate) taxable_amount: Decimal,
    pub(crate) tax_amount: Decimal,
}
impl VatBreakdown {
    /// Returns `false` if the VAT rate (`cbc:Percent`) is omitted from XML.
    pub fn has_vat_rate(&self) -> bool {
        !self.omitted_rate
    }
    /// Marks the subtotal so its VAT rate (`cbc:Percent`) is omitted from XML.
    ///
    /// # Errors
    /// Returns [`InvoiceError::Validation`] with an [`InvoiceField::VatBreakdownRate`] /
    /// [`ValidationKind::OutOfRange`] issue unless the category is
    /// [`VatCategory::OutOfScope`] and the rate is zero.
    pub fn omit_vat_rate(mut self) -> Result<Self> {
        if self.category != VatCategory::OutOfScope || self.rate != Decimal::ZERO {
            return Err(line_builder::invalid(
                InvoiceField::VatBreakdownRate,
                ValidationKind::OutOfRange,
            ));
        }
        self.omitted_rate = true;
        Ok(self)
    }
    pub(crate) fn check_against(&self, expected: &Self, line_count: usize) -> Result<()> {
        line_builder::check_supplied(
            InvoiceField::VatBreakdownTaxableAmount,
            self.taxable_amount,
            expected.taxable_amount,
            Decimal::ZERO,
        )?;
        let tolerance = if self.category == VatCategory::Standard {
            Decimal::from(line_count as i64).product_rounded("0.01".parse()?, false)?
        } else {
            Decimal::ZERO
        };
        if self.tax_amount < Decimal::ZERO {
            return Err(line_builder::invalid(
                InvoiceField::VatBreakdownTaxAmount,
                ValidationKind::OutOfRange,
            ));
        }
        line_builder::check_supplied(
            InvoiceField::VatBreakdownTaxAmount,
            self.tax_amount,
            self.taxable_amount.vat_tolerance_center(self.rate)?,
            tolerance,
        )
    }

    /// Checks the VAT that an advance invoice states, in the line that deducts it.
    ///
    /// The advance invoice can differ from taxable times rate by 0.01 for each of its lines, as in
    /// [`check_against`](Self::check_against). Their number is not known here, so this allows for
    /// one line per 1.00 of the taxable amount: at least 100 and at most 10,000 lines.
    pub(crate) fn check_prepayment(&self) -> Result<()> {
        let rate = if self.category == VatCategory::Standard {
            self.rate
        } else {
            Decimal::ZERO
        };
        // Without a rate or an amount there is nothing to round.
        let tolerance = if rate == Decimal::ZERO || self.taxable_amount == Decimal::ZERO {
            Decimal::ZERO
        } else {
            self.taxable_amount
                .clamp(100.into(), 10_000.into())
                .product_rounded(1.into(), true)?
        };
        line_builder::check_supplied(
            InvoiceField::VatBreakdownTaxAmount,
            self.tax_amount,
            self.taxable_amount.product_rounded(rate, true)?,
            tolerance,
        )
    }

    /// Supplied line-level tax subtotal (for example a prepayment adjustment).
    ///
    /// This does not compare the amounts. [`InvoiceBuilder::build`] compares them in
    /// [prepayment lines](LineItem::prepayment).
    ///
    /// # Errors
    /// Returns [`InvoiceError::Validation`] with an [`ValidationKind::OutOfRange`] issue for
    /// [`InvoiceField::VatBreakdownRate`], [`InvoiceField::VatBreakdownTaxableAmount`] or
    /// [`InvoiceField::VatBreakdownTaxAmount`], the first that is negative or has more than
    /// two decimal places, or for a rate above 100.
    pub fn new(
        category: VatCategory,
        rate: Decimal,
        taxable_amount: Decimal,
        tax_amount: Decimal,
    ) -> Result<Self> {
        for (field, out_of_range) in [
            (
                InvoiceField::VatBreakdownRate,
                line_builder::rate_out_of_range(rate),
            ),
            (
                InvoiceField::VatBreakdownTaxableAmount,
                line_builder::amount_out_of_range(taxable_amount),
            ),
            (
                InvoiceField::VatBreakdownTaxAmount,
                line_builder::amount_out_of_range(tax_amount),
            ),
        ] {
            if out_of_range {
                return Err(line_builder::invalid(field, ValidationKind::OutOfRange));
            }
        }
        Ok(Self {
            omitted_rate: false,
            category,
            rate,
            taxable_amount,
            tax_amount,
            exemption: TaxExemption::default(),
        })
    }
    /// Replaces the subtotal's VAT exemption code and reason.
    pub fn with_exemption(mut self, exemption: TaxExemption) -> Self {
        self.exemption = exemption;
        self
    }

    /// Returns the VAT exemption code and reason.
    pub fn exemption(&self) -> &TaxExemption {
        &self.exemption
    }
    /// Returns the VAT category.
    pub fn category(&self) -> VatCategory {
        self.category
    }
    /// Returns the VAT rate percentage.
    pub fn rate(&self) -> Decimal {
        self.rate
    }
    /// Returns the taxable amount for this category and rate.
    pub fn taxable_amount(&self) -> Decimal {
        self.taxable_amount
    }
    /// Returns the VAT amount for this category and rate.
    pub fn tax_amount(&self) -> Decimal {
        self.tax_amount
    }
}
impl InvoiceTotals {
    pub(crate) fn from_data(data: &InvoiceData) -> Result<Self> {
        let mut line_extension = Decimal::ZERO;
        let mut groups: Vec<VatBreakdown> = Vec::new();
        for line in data.line_items.iter() {
            if line.is_prepayment_adjustment() {
                continue;
            }
            line_extension = line_extension.add(line.total_amount)?;
            if let Some(group) = groups
                .iter_mut()
                .find(|g| g.category == line.vat_category && g.rate == line.vat_rate)
            {
                group.taxable_amount = group.taxable_amount.add(line.total_amount)?;
            } else {
                groups.push(VatBreakdown {
                    omitted_rate: false,
                    exemption: TaxExemption::default(),
                    category: line.vat_category,
                    rate: line.vat_rate,
                    taxable_amount: line.total_amount,
                    tax_amount: Decimal::ZERO,
                });
            }
        }
        for adjustment in &data.adjustments {
            let index = groups
                .iter()
                .position(|g| g.category == adjustment.category && g.rate == adjustment.rate);
            let index = index.unwrap_or_else(|| {
                groups.push(VatBreakdown {
                    omitted_rate: false,
                    category: adjustment.category,
                    rate: adjustment.rate,
                    taxable_amount: Decimal::ZERO,
                    tax_amount: Decimal::ZERO,
                    exemption: TaxExemption::default(),
                });
                groups.len() - 1
            });
            let group = &mut groups[index];
            group.taxable_amount = if adjustment.kind.is_charge() {
                group.taxable_amount.add(adjustment.amount)?
            } else {
                group.taxable_amount.sub(adjustment.amount)?
            };
        }
        let mut tax_amount = Decimal::ZERO;
        // Validate final group balances: an allowance may precede a charge
        // that restores the same group's taxable amount.
        for group in &mut groups {
            if group.taxable_amount < Decimal::ZERO {
                return Err(ValidationError::new(vec![ValidationIssue::new(
                    InvoiceField::InvoiceLevelDiscount,
                    ValidationKind::OutOfRange,
                    None,
                )])
                .into());
            }
            group.tax_amount = group.taxable_amount.product_rounded(group.rate, true)?;
            tax_amount = tax_amount.add(group.tax_amount)?;
        }
        let allowance_total = data.adjustment_total(AdjustmentKind::Allowance)?;
        let charge_total = data.adjustment_total(AdjustmentKind::Charge)?;
        let taxable_amount = line_extension.sub(allowance_total)?.add(charge_total)?;
        let tax_inclusive_amount = taxable_amount.add(tax_amount)?;
        Ok(Self {
            omitted_optional_amounts: [false; 4],
            line_extension,
            tax_amount,
            allowance_total,
            charge_total,
            taxable_amount,
            tax_inclusive_amount,
            prepaid_amount: Decimal::ZERO,
            payable_rounding_amount: Decimal::ZERO,
            payable_amount: tax_inclusive_amount,
            groups,
        })
    }
    /// Returns the sum of line net amounts (`cbc:LineExtensionAmount`), excluding prepayment adjustment lines.
    pub fn line_extension(&self) -> Decimal {
        self.line_extension
    }
    /// Returns the total VAT amount in the document currency.
    pub fn tax_amount(&self) -> Decimal {
        self.tax_amount
    }
    /// Returns the total of document-level allowances (`cbc:AllowanceTotalAmount`).
    pub fn allowance_total(&self) -> Decimal {
        self.allowance_total
    }
    /// Returns the total of document-level charges (`cbc:ChargeTotalAmount`).
    pub fn charge_total(&self) -> Decimal {
        self.charge_total
    }
    /// Returns the total excluding VAT (`cbc:TaxExclusiveAmount`): line total minus allowances plus charges.
    pub fn taxable_amount(&self) -> Decimal {
        self.taxable_amount
    }
    /// Returns the total including VAT (`cbc:TaxInclusiveAmount`).
    pub fn tax_inclusive_amount(&self) -> Decimal {
        self.tax_inclusive_amount
    }
    /// Returns the amount already paid (`cbc:PrepaidAmount`).
    pub fn prepaid_amount(&self) -> Decimal {
        self.prepaid_amount
    }
    /// Returns the rounding applied to the payable amount (`cbc:PayableRoundingAmount`).
    pub fn payable_rounding_amount(&self) -> Decimal {
        self.payable_rounding_amount
    }
    /// Returns the amount due for payment (`cbc:PayableAmount`).
    pub fn payable_amount(&self) -> Decimal {
        self.payable_amount
    }
    /// Returns the VAT breakdown, one entry per VAT category and rate.
    pub fn vat_breakdown(&self) -> &[VatBreakdown] {
        &self.groups
    }
}
