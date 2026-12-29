//! Native translations of the selected SDK predicates. See metadata.rs and the
//! pinned catalog for exact source sites. Upstream expressions retain their
//! recorded LGPL-3.0 terms; see THIRD_PARTY_NOTICES.md.
use super::{
    FailureKind,
    decimal::ExactDecimal,
    xml::{CAC, CBC, NodeId, UBL, XmlView, normalize_space},
};
use crate::Timestamp;
use std::{
    cell::{OnceCell, RefCell},
    collections::{HashMap, HashSet},
};

#[derive(Debug, Clone, Copy)]
pub(super) enum Check {
    Identity(super::identity::IdentityCheck),
    KsaField(super::ksa_fields::KsaFieldCheck),
    Structural(super::structural::Context, super::structural::Requirement),
    CodeList(super::code_lists::CodeListCheck),
    Totals(super::totals::TotalsCheck),
    KsaBuyer(super::ksa_buyer::KsaBuyerCheck),
    KsaCommon(super::ksa_common::KsaCommonCheck),
    Vat(super::vat::VatCheck),
    KsaAdjustment(super::ksa_adjustments::KsaAdjustmentCheck),
    KsaExemption(super::ksa_exemptions::KsaExemptionCheck),
    KsaCurrency(super::ksa_currency::KsaCurrencyCheck),
    KsaDate(super::ksa_dates::KsaDateCheck),
    KsaPrepayment(super::ksa_prepayment::KsaPrepaymentCheck),
    KsaArithmetic(super::ksa_arithmetic::KsaArithmeticCheck),
    LineSum,
    TotalScale(&'static str),
    InclusiveTotal,
    ItemName,
    LineAllowanceScale(&'static str),
    TaxSum,
    TaxScale(&'static str),
    TaxCurrency,
    BareTaxTotal,
}

pub(super) struct Facts<'a> {
    xml: &'a XmlView,
    instant: Timestamp,
    digits: usize,
    vat: super::vat::VatCache,
    line_sum: OnceCell<Result<ExactDecimal, FailureKind>>,
    totals: super::totals::TotalsCache,
    document_currency: OnceCell<Result<String, FailureKind>>,
    /// Whether an element has exactly one `TaxTotal` without subtotals.
    one_bare_total: RefCell<HashMap<Option<NodeId>, bool>>,
    document_currencies: Vec<NodeId>,
    tax_currencies: Vec<NodeId>,
}

impl Check {
    /// Whether the result is the same for every context.
    pub fn ignores_context(self) -> bool {
        match self {
            Self::Identity(check) => check.ignores_context(),
            Self::KsaBuyer(check) => check.ignores_context(),
            Self::KsaCurrency(check) => check.ignores_context(),
            _ => false,
        }
    }
}

impl<'a> Facts<'a> {
    pub fn new(xml: &'a XmlView, digits: usize, instant: Timestamp) -> Self {
        Self {
            xml,
            instant,
            digits,
            vat: Default::default(),
            line_sum: OnceCell::new(),
            totals: Default::default(),
            document_currency: OnceCell::new(),
            one_bare_total: RefCell::default(),
            document_currencies: xml.all(CBC, "DocumentCurrencyCode"),
            tax_currencies: xml.all(CBC, "TaxCurrencyCode"),
        }
    }

    pub fn contexts(&self, check: Check) -> Result<Vec<NodeId>, FailureKind> {
        let xml = self.xml;
        Ok(match check {
            Check::Identity(check) => check.contexts(xml),
            Check::KsaField(check) => check.contexts(xml),
            Check::Totals(check) => check.contexts(xml),
            Check::CodeList(check) => check.contexts(xml),
            Check::Structural(context, _) => context.nodes(xml),
            Check::KsaBuyer(check) => check.contexts(xml),
            Check::KsaCommon(check) => check.contexts(xml),
            Check::Vat(check) => check.contexts(xml),
            Check::KsaAdjustment(check) => check.contexts(xml),
            Check::KsaExemption(check) => check.contexts(xml)?,
            Check::KsaCurrency(check) => check.contexts(xml)?,
            Check::KsaDate(check) => check.contexts(xml),
            Check::KsaPrepayment(check) => check.contexts(xml)?,
            Check::KsaArithmetic(check) => check.contexts(xml),
            Check::LineSum | Check::TotalScale(_) => xml.all(CAC, "LegalMonetaryTotal"),
            Check::InclusiveTotal => vec![0],
            Check::ItemName => {
                let mut lines = xml.all(CAC, "InvoiceLine");
                lines.extend(xml.all(CAC, "CreditNoteLine"));
                lines.sort_unstable();
                lines
            }
            Check::LineAllowanceScale(_) => xml
                .all(CAC, "AllowanceCharge")
                .into_iter()
                .filter(|&id| {
                    xml.parent(id).is_some_and(|parent| {
                        xml.is(parent, CAC, "InvoiceLine") || xml.is(parent, CAC, "CreditNoteLine")
                    })
                })
                .collect(),
            Check::TaxSum => xml.children(0, CAC, "TaxTotal"),
            Check::TaxScale(currency) => {
                let currencies: HashSet<_> = if currency == "DocumentCurrencyCode" {
                    &self.document_currencies
                } else {
                    &self.tax_currencies
                }
                .iter()
                .map(|&currency| xml.node(currency).text.as_str())
                .collect();
                xml.all(CBC, "TaxAmount")
                    .into_iter()
                    .filter(|&id| {
                        xml.parent(id).is_some_and(|parent| {
                            xml.is(parent, CAC, "TaxTotal")
                                && xml
                                    .parent(parent)
                                    .is_some_and(|invoice| xml.is(invoice, UBL, "Invoice"))
                        }) && xml
                            .attribute(id, "", "currencyID")
                            .is_some_and(|value| currencies.contains(value))
                    })
                    .collect()
            }
            Check::TaxCurrency | Check::BareTaxTotal => self.tax_currencies.clone(),
        })
    }

    pub fn location(&self, check: Check, node: NodeId) -> std::borrow::Cow<'_, str> {
        if let Check::KsaCurrency(super::ksa_currency::KsaCurrencyCheck::CurrencyCode) = check {
            std::borrow::Cow::Owned(
                super::ksa_currency::KsaCurrencyCheck::CurrencyCode.location(self.xml, node),
            )
        } else {
            std::borrow::Cow::Borrowed(self.xml.location(node))
        }
    }

    fn decimal(&self, nodes: &[NodeId]) -> Result<Option<ExactDecimal>, FailureKind> {
        self.xml
            .singleton_text(nodes)?
            .map(|text| ExactDecimal::parse(text, self.digits))
            .transpose()
    }

    fn amount(&self, parent: NodeId, field: &str) -> Result<Option<ExactDecimal>, FailureKind> {
        self.decimal(&self.xml.children(parent, CBC, field))
    }

    fn sum(&self, parents: &[NodeId], field: &str) -> Result<ExactDecimal, FailureKind> {
        let mut total = ExactDecimal::zero();
        for &parent in parents {
            if let Some(amount) = self.amount(parent, field)? {
                total = total.add(&amount, self.digits)?;
            }
        }
        Ok(total)
    }

    fn scale(&self, nodes: &[NodeId]) -> Result<bool, FailureKind> {
        // substring-after((), '.') is the empty string. Whitespace following the
        // decimal point counts, and string-length counts Unicode code points.
        Ok(self
            .xml
            .singleton_text(nodes)?
            .unwrap_or("")
            .split_once('.')
            .is_none_or(|(_, fraction)| fraction.chars().count() <= 2))
    }

    pub fn passes(&self, check: Check, node: NodeId) -> Result<bool, FailureKind> {
        let xml = self.xml;
        match check {
            Check::Identity(check) => check.passes(xml, node),
            Check::KsaField(check) => check.passes(xml, node),
            Check::Totals(check) => check.passes(xml, node, self.digits, &self.totals),
            Check::CodeList(check) => check.passes(xml, node),
            Check::Structural(context, requirement) => {
                Ok(!context.applies(xml, node)? || requirement.passes(xml, node)?)
            }
            Check::KsaBuyer(check) => check.passes(xml, node),
            Check::KsaCommon(check) => check.passes(xml, node),
            Check::Vat(check) => check.passes(xml, node, self.digits, &self.vat),
            Check::KsaAdjustment(check) => check.passes(xml, node, self.digits),
            Check::KsaExemption(check) => check.passes(xml, node, self.digits),
            Check::KsaCurrency(check) => check.passes(xml, node, &self.document_currency),
            Check::KsaDate(check) => check.passes(xml, node, self.instant, self.digits),
            Check::KsaPrepayment(check) => check.passes(xml, node, self.digits),
            Check::KsaArithmetic(check) => check.passes(xml, node, self.digits),
            Check::LineSum => {
                let amount = self.amount(node, "LineExtensionAmount")?;
                let sum = self
                    .line_sum
                    .get_or_init(|| {
                        let mut lines = xml.all(CAC, "InvoiceLine");
                        lines.extend(xml.all(CAC, "CreditNoteLine"));
                        lines.sort_unstable();
                        self.sum(&lines, "LineExtensionAmount")
                    })
                    .as_ref()
                    .map_err(Clone::clone)?;
                Ok(amount.is_some_and(|amount| amount == sum.round(2)))
            }
            Check::TotalScale(field) => self.scale(&xml.children(node, CBC, field)),
            Check::InclusiveTotal => self.inclusive_total(),
            Check::ItemName => Ok(xml.children(node, CAC, "Item").iter().any(|&item| {
                xml.children(item, CBC, "Name")
                    .iter()
                    .any(|&name| !xml.node(name).text.is_empty())
            })),
            Check::LineAllowanceScale(field) => {
                if !self.has_indicator(node, false)? {
                    return Ok(true);
                }
                let line = xml.parent(node).expect("selected allowance has a parent");
                if xml.is(line, CAC, "InvoiceLine")
                    && (xml
                        .parent(line)
                        .is_some_and(|root| xml.is_document_root(root))
                        || self.has_indicator(node, true)?)
                {
                    // cen:template:007 is empty but wins for direct lines.
                    // cen:template:009 also wins for any InvoiceLine charge,
                    // including a repeated indicator sequence containing both.
                    return Ok(true);
                }
                self.scale(&xml.children(node, CBC, field))
            }
            Check::TaxSum => {
                let subtotals = xml.children(node, CAC, "TaxSubtotal");
                if subtotals.is_empty() {
                    return Ok(true);
                }
                let amount = self.amount(node, "TaxAmount")?;
                let sum = self.sum(&subtotals, "TaxAmount")?.round(2);
                Ok(amount.is_some_and(|amount| amount == sum))
            }
            // These are distinct patterns (d7e353 and d7e362); next-match runs
            // both on a SAR tax amount when both currency codes are SAR.
            Check::TaxScale(_) => self.scale(&[node]),
            Check::TaxCurrency => Ok(normalize_space(&xml.node(node).text.to_uppercase()) == "SAR"),
            Check::BareTaxTotal => {
                let parent = xml.parent(node);
                let mut known = self.one_bare_total.borrow_mut();
                Ok(*known.entry(parent).or_insert_with(|| {
                    parent.map_or(0, |parent| {
                        xml.children(parent, CAC, "TaxTotal")
                            .into_iter()
                            .filter(|&tax| xml.children(tax, CAC, "TaxSubtotal").is_empty())
                            .count()
                    }) == 1
                }))
            }
        }
    }

    fn has_indicator(&self, node: NodeId, expected: bool) -> Result<bool, FailureKind> {
        for id in self.xml.children(node, CBC, "ChargeIndicator") {
            let value = match normalize_space(&self.xml.node(id).text).as_str() {
                "false" | "0" => false,
                "true" | "1" => true,
                _ => return Err(FailureKind::InvalidBoolean),
            };
            if value == expected {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn inclusive_total(&self) -> Result<bool, FailureKind> {
        let xml = self.xml;
        let taxes = xml.children(0, CAC, "TaxTotal");
        let mut stated = HashMap::new();
        let mut agrees = None;
        // The full conjunction is inside `every ... satisfies`. With no
        // DocumentCurrencyCode its value is true, even if totals differ.
        for currency in xml.children(0, CBC, "DocumentCurrencyCode") {
            let currency = xml.node(currency).text.as_str();
            let is_stated = match stated.get(currency) {
                Some(&known) => known,
                None => {
                    let found = self.states_tax_in(&taxes, currency)?;
                    stated.insert(currency, found);
                    found
                }
            };
            if !is_stated {
                return Ok(false);
            }
            // The rest of the conjunction does not depend on the currency.
            let agrees = match agrees {
                Some(known) => known,
                None => *agrees.insert(self.inclusive_total_agrees(&taxes)?),
            };
            if !agrees {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Whether a `TaxTotal` has an amount in `currency`.
    fn states_tax_in(&self, taxes: &[NodeId], currency: &str) -> Result<bool, FailureKind> {
        let xml = self.xml;
        let mut found = false;
        for &tax in taxes {
            let amounts: Vec<_> = xml
                .children(tax, CBC, "TaxAmount")
                .into_iter()
                .filter(|&amount| xml.attribute(amount, "", "currencyID") == Some(currency))
                .collect();
            // An error in a later amount counts too.
            found |= self.decimal(&amounts)?.is_some();
        }
        Ok(found)
    }

    fn inclusive_total_agrees(&self, taxes: &[NodeId]) -> Result<bool, FailureKind> {
        let xml = self.xml;
        // Each path step constructs at most one decimal per total; the
        // arithmetic operand as a whole must still be a singleton.
        let mut exclusive = Vec::new();
        let mut inclusive = Vec::new();
        for total in xml.children(0, CAC, "LegalMonetaryTotal") {
            if let Some(amount) = self.amount(total, "TaxExclusiveAmount")? {
                exclusive.push(amount);
            }
            if let Some(amount) = self.amount(total, "TaxInclusiveAmount")? {
                inclusive.push(amount);
            }
        }
        let exclusive = match exclusive.as_slice() {
            [] => return Ok(false),
            [value] => value,
            _ => return Err(FailureKind::Cardinality),
        };
        let subtotals: Vec<_> = taxes
            .iter()
            .flat_map(|&tax| xml.children(tax, CAC, "TaxSubtotal"))
            .collect();
        let sum = self.sum(&subtotals, "TaxAmount")?;
        let expected = exclusive.add(&sum, self.digits)?.round(2);
        Ok(inclusive.contains(&expected))
    }
}
