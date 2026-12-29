//! Remaining legal monetary reconciliation from the pinned CEN profile.
//! Translated predicates retain LGPL-3.0; see the source-site metadata.
use super::{
    FailureKind,
    decimal::{ExactDecimal, parse_double},
    structural::indicator,
    xml::{CAC, NodeId, UBL, XmlView, a, b, normalize_space},
};
use std::{
    cell::{OnceCell, RefCell},
    collections::HashMap,
};

type SumAndCount = Result<(ExactDecimal, usize), FailureKind>;

/// Sums that every `LegalMonetaryTotal` needs again.
#[derive(Default)]
pub(super) struct TotalsCache {
    /// The sum of the lines, as the stylesheet adds them: in `xs:double`.
    line_sum: OnceCell<Result<ExactDecimal, FailureKind>>,
    /// The sum and number of the allowances or, with `true`, charges of a parent.
    adjustments: RefCell<HashMap<(NodeId, bool), SumAndCount>>,
}

#[derive(Debug, Clone, Copy)]
pub(super) enum TotalsCheck {
    AllowanceSum,
    EmptyChargeSum,
    ChargeSum,
    EmptyChargeExclusive,
    Exclusive,
    Payable,
}

impl TotalsCheck {
    pub fn contexts(self, xml: &XmlView) -> Vec<NodeId> {
        xml.all(CAC, "LegalMonetaryTotal")
    }
    pub fn passes(
        self,
        xml: &XmlView,
        node: NodeId,
        digits: usize,
        cache: &TotalsCache,
    ) -> Result<bool, FailureKind> {
        let amount = |field: &'static str| decimal(xml, &xml.path(node, &[b(field)]), digits);
        let empty_charge = || {
            let nodes = xml.path(node, &[b("ChargeTotalAmount")]);
            Ok::<_, FailureKind>(
                xml.singleton_text(&nodes)?
                    .is_some_and(|s| normalize_space(s).is_empty()),
            )
        };
        match self {
            Self::EmptyChargeSum | Self::EmptyChargeExclusive => Ok(!empty_charge()?),
            Self::AllowanceSum | Self::ChargeSum => {
                let charge = matches!(self, Self::ChargeSum);
                if charge && empty_charge()? {
                    return Ok(true);
                }
                let (sum, count) = match xml.parent(node) {
                    Some(parent) => cache
                        .adjustments
                        .borrow_mut()
                        .entry((parent, charge))
                        .or_insert_with(|| adjustments(xml, parent, charge, digits))
                        .clone()?,
                    None => (ExactDecimal::zero(), 0),
                };
                let actual = amount(if charge {
                    "ChargeTotalAmount"
                } else {
                    "AllowanceTotalAmount"
                })?;
                Ok(match actual {
                    Some(value) => value == sum.round(2),
                    None => count == 0,
                })
            }
            Self::Exclusive => {
                if empty_charge()? {
                    return Ok(true);
                }
                let exclusive = amount("TaxExclusiveAmount")?;
                let charge = amount("ChargeTotalAmount")?;
                let allowance = amount("AllowanceTotalAmount")?;
                let expected = if charge.is_none() && allowance.is_none() {
                    amount("LineExtensionAmount")?
                } else {
                    // The source calls xs:decimal(sum(raw node sequence)). Raw
                    // untyped values promote to double, unlike BR-CO-10's
                    // explicit decimal conversion of each individual line.
                    let mut sum = cache
                        .line_sum
                        .get_or_init(|| {
                            let mut sum = 0.0;
                            if xml.is(0, UBL, "Invoice") {
                                for id in xml.path(0, &[a("InvoiceLine"), b("LineExtensionAmount")])
                                {
                                    sum += parse_double(&xml.node(id).text)?;
                                }
                            }
                            ExactDecimal::from_double(sum, digits)
                        })
                        .as_ref()
                        .map_err(Clone::clone)?
                        .clone();
                    if let Some(charge) = charge {
                        sum = sum.add(&charge, digits)?;
                    }
                    if let Some(allowance) = allowance {
                        sum = sum.subtract(&allowance, digits)?;
                    }
                    Some(sum.round(2))
                };
                Ok(matches!((exclusive, expected), (Some(a), Some(b)) if a == b))
            }
            Self::Payable => {
                let payable = amount("PayableAmount")?;
                let inclusive = amount("TaxInclusiveAmount")?;
                let prepaid = amount("PrepaidAmount")?;
                let rounding = amount("PayableRoundingAmount")?;
                let (Some(payable), Some(inclusive)) = (payable, inclusive) else {
                    return Ok(false);
                };
                Ok(match (prepaid, rounding) {
                    (None, None) => payable == inclusive,
                    (Some(prepaid), None) => {
                        payable == inclusive.subtract(&prepaid, digits)?.round(2)
                    }
                    (None, Some(rounding)) => {
                        payable.subtract(&rounding, digits)?.round(2) == inclusive
                    }
                    (Some(prepaid), Some(rounding)) => {
                        payable.subtract(&rounding, digits)?.round(2)
                            == inclusive.subtract(&prepaid, digits)?.round(2)
                    }
                })
            }
        }
    }
}

/// The sum of the allowances or charges of `parent`, and how many there are.
fn adjustments(xml: &XmlView, parent: NodeId, charge: bool, digits: usize) -> SumAndCount {
    let mut sum = ExactDecimal::zero();
    let mut count = 0;
    for adjustment in xml.path(parent, &[a("AllowanceCharge")]) {
        if indicator(xml, adjustment, charge)? {
            count += 1;
            if let Some(value) = decimal(xml, &xml.path(adjustment, &[b("Amount")]), digits)? {
                sum = sum.add(&value, digits)?;
            }
        }
    }
    Ok((sum, count))
}

fn decimal(
    xml: &XmlView,
    nodes: &[NodeId],
    digits: usize,
) -> Result<Option<ExactDecimal>, FailureKind> {
    xml.singleton_text(nodes)?
        .map(|text| ExactDecimal::parse(text, digits))
        .transpose()
}
