//! Currency and lexical numeric checks translated from the pinned KSA profile.
//! Source expressions retain LGPL-3.0 terms recorded in the source catalog.
use super::{
    FailureKind,
    decimal::parse_double,
    xml::{CBC, Name, NodeId, UBL, XmlView, a, b, normalize_space},
};
use std::cell::OnceCell;
#[derive(Debug, Clone, Copy)]
pub(super) enum KsaCurrencyCheck {
    CurrencyCode,
    AmountCurrency,
    Boolean,
    Nonnegative,
    ExchangeFields,
    ExchangeSource,
    ExchangeTarget,
    ExchangeRateLength,
}
impl KsaCurrencyCheck {
    pub fn contexts(self, xml: &XmlView) -> Result<Vec<NodeId>, FailureKind> {
        use KsaCurrencyCheck::*;
        let mut nodes = match self {
            CurrencyCode => {
                let mut nodes = xml.all(CBC, "DocumentCurrencyCode");
                for path in [
                    &[
                        a("InvoiceLine"),
                        a("TaxTotal"),
                        a("TaxSubtotal"),
                        b("TaxAmount"),
                    ][..],
                    &[
                        a("InvoiceLine"),
                        a("TaxTotal"),
                        a("TaxSubtotal"),
                        b("TaxableAmount"),
                    ][..],
                    &[a("LegalMonetaryTotal"), b("PayableRoundingAmount")][..],
                ] {
                    nodes.extend(
                        xml.all_path(path)
                            .into_iter()
                            .filter(|&n| xml.attribute(n, "", "currencyID").is_some()),
                    );
                }
                nodes
            }
            AmountCurrency => {
                let mut nodes = xml
                    .elements()
                    .filter(|(_, n)| n.namespace == CBC && AMOUNTS.contains(&n.name.as_str()))
                    .map(|(id, _)| id)
                    .collect::<Vec<_>>();
                for field in ["TaxableAmount", "TaxAmount"] {
                    nodes.extend(xml.all_path(&[
                        (UBL, "Invoice"),
                        a("TaxTotal"),
                        a("TaxSubtotal"),
                        b(field),
                    ]));
                    nodes.extend(xml.all_path(&[
                        a("InvoiceLine"),
                        a("TaxTotal"),
                        a("TaxSubtotal"),
                        b(field),
                    ]));
                }
                for field in ["TaxAmount", "RoundingAmount"] {
                    nodes.extend(xml.all_path(&[a("InvoiceLine"), a("TaxTotal"), b(field)]));
                }
                nodes
            }
            Boolean => xml.all_path(&[a("AllowanceCharge"), b("ChargeIndicator")]),
            Nonnegative => {
                let mut nodes = Vec::new();
                for path in NONNEGATIVE {
                    let mut full = vec![(UBL, "Invoice")];
                    full.extend_from_slice(path);
                    nodes.extend(xml.all_path(&full));
                }
                for sub in xml.all_path(&[(UBL, "Invoice"), a("TaxTotal"), a("TaxSubtotal")]) {
                    if normalize_space(
                        xml.singleton_text(&xml.path(sub, &[a("TaxCategory"), b("ID")]))?
                            .unwrap_or(""),
                    ) != "O"
                    {
                        nodes.extend(xml.path(sub, &[b("TaxableAmount")]));
                    }
                }
                nodes
            }
            _ => {
                let mut nodes = xml.all(CBC, "DocumentCurrencyCode");
                nodes.extend(xml.all(CBC, "TaxCurrencyCode"));
                if xml.is(0, UBL, "Invoice") {
                    nodes.extend(xml.path(0, &[a("TaxExchangeRate")]));
                }
                nodes
            }
        };
        nodes.sort_unstable();
        nodes.dedup();
        Ok(nodes)
    }
    pub fn location(self, xml: &XmlView, node: NodeId) -> String {
        let path = xml.location(node);
        if matches!(self, Self::CurrencyCode) && !xml.is(node, CBC, "DocumentCurrencyCode") {
            format!("{path}/@currencyID")
        } else {
            path.to_owned()
        }
    }
    /// Whether the test is about the whole document, and not about its context.
    pub fn ignores_context(self) -> bool {
        use KsaCurrencyCheck::*;
        matches!(
            self,
            ExchangeFields | ExchangeSource | ExchangeTarget | ExchangeRateLength
        )
    }
    /// `document_currency` keeps the normalized currency, which every amount is compared with.
    pub fn passes(
        self,
        xml: &XmlView,
        node: NodeId,
        document_currency: &OnceCell<Result<String, FailureKind>>,
    ) -> Result<bool, FailureKind> {
        use KsaCurrencyCheck::*;
        let exchange = |field| {
            if xml.is(0, UBL, "Invoice") {
                xml.path(0, &[a("TaxExchangeRate"), b(field)])
            } else {
                vec![]
            }
        };
        let nonempty = |nodes: &[NodeId]| nodes.iter().any(|&n| !xml.node(n).text.is_empty());
        Ok(match self {
            CurrencyCode => {
                let value = if xml.is(node, CBC, "DocumentCurrencyCode") {
                    &xml.node(node).text
                } else {
                    xml.attribute(node, "", "currencyID")
                        .expect("selected attribute")
                };
                let value = normalize_space(value);
                !value.contains(' ')
                    && super::code_lists::CURRENCIES.contains(&format!(" {value} "))
            }
            AmountCurrency => {
                let Some(code) = xml.attribute(node, "", "currencyID") else {
                    return Ok(false);
                };
                let currency = document_currency
                    .get_or_init(|| {
                        let codes = xml.all(CBC, "DocumentCurrencyCode");
                        Ok(normalize_space(xml.singleton_text(&codes)?.unwrap_or("")))
                    })
                    .as_ref()
                    .map_err(Clone::clone)?;
                currency_contains(currency, code)? && !code.is_empty()
            }
            Boolean => match xml.node(node).text.trim_matches(super::xml::is_xml_space) {
                "true" | "false" | "1" | "0" => true,
                _ => return Err(FailureKind::InvalidBoolean),
            },
            Nonnegative => {
                xml.node(node).text.is_empty() || parse_double(&xml.node(node).text)? >= 0.0
            }
            ExchangeFields => {
                !xml.is(0, UBL, "Invoice")
                    || xml.path(0, &[a("TaxExchangeRate")]).is_empty()
                    || [
                        "SourceCurrencyCode",
                        "TargetCurrencyCode",
                        "CalculationRate",
                    ]
                    .iter()
                    .all(|&field| nonempty(&exchange(field)))
            }
            ExchangeSource | ExchangeTarget => {
                let (field, currency) = if matches!(self, ExchangeSource) {
                    ("SourceCurrencyCode", "DocumentCurrencyCode")
                } else {
                    ("TargetCurrencyCode", "TaxCurrencyCode")
                };
                let values = exchange(field);
                if !nonempty(&values) {
                    return Ok(true);
                }
                let code = xml.singleton_text(&values)?.unwrap_or("");
                let currency =
                    normalize_space(xml.singleton_text(&xml.all(CBC, currency))?.unwrap_or(""));
                currency_contains(&currency, code)?
            }
            ExchangeRateLength => {
                let values = exchange("CalculationRate");
                !nonempty(&values)
                    || normalize_space(xml.singleton_text(&values)?.unwrap_or(""))
                        .chars()
                        .count()
                        < 15
            }
        })
    }
}
/// The stylesheet has `matches(currency, code)`, so the invoice supplies a regular
/// expression. Here a code with a character that is special in one is refused (`SDK-CURRENCY-001`
/// in sdk-parity.md). For any other code, `matches` asks if it is a part of the currency.
fn currency_contains(currency: &str, code: &str) -> Result<bool, FailureKind> {
    // The currency is searched once for every amount, so its length has a limit.
    if currency.len() > 4096 {
        return Err(FailureKind::Limit("currency bytes"));
    }
    // A code has no limit of its own: one that is longer than the currency is not a part of it.
    Ok(code.len() <= currency.len() && !code.contains(SPECIAL) && currency.contains(code))
}
pub(super) const SPECIAL: [char; 14] = [
    '\\', '|', '.', '?', '*', '+', '(', ')', '{', '}', '[', ']', '^', '$',
];
const AMOUNTS: &[&str] = &[
    "Amount",
    "BaseAmount",
    "LineExtensionAmount",
    "PriceAmount",
    "TaxExclusiveAmount",
    "TaxInclusiveAmount",
    "AllowanceTotalAmount",
    "ChargeTotalAmount",
    "PrepaidAmount",
    "PayableRoundingAmount",
    "PayableAmount",
];
const NONNEGATIVE: &[&[Name]] = &[
    &[a("AllowanceCharge"), b("Amount")],
    &[a("AllowanceCharge"), b("BaseAmount")],
    &[a("TaxTotal"), a("TaxSubtotal"), b("TaxAmount")],
    &[a("LegalMonetaryTotal"), b("LineExtensionAmount")],
    &[a("LegalMonetaryTotal"), b("TaxExclusiveAmount")],
    &[a("LegalMonetaryTotal"), b("TaxInclusiveAmount")],
    &[a("LegalMonetaryTotal"), b("AllowanceTotalAmount")],
    &[a("LegalMonetaryTotal"), b("ChargeTotalAmount")],
    &[a("LegalMonetaryTotal"), b("PrepaidAmount")],
    &[a("TaxTotal"), b("TaxAmount")],
    &[a("InvoiceLine"), a("AllowanceCharge"), b("Amount")],
    &[a("InvoiceLine"), a("AllowanceCharge"), b("BaseAmount")],
    &[a("InvoiceLine"), a("TaxTotal"), b("TaxAmount")],
    &[a("InvoiceLine"), a("Price"), b("PriceAmount")],
    &[
        a("InvoiceLine"),
        a("Price"),
        a("AllowanceCharge"),
        b("Amount"),
    ],
    &[
        a("InvoiceLine"),
        a("Price"),
        a("AllowanceCharge"),
        b("BaseAmount"),
    ],
    &[a("InvoiceLine"), b("InvoicedQuantity")],
    &[
        a("InvoiceLine"),
        a("TaxTotal"),
        a("TaxSubtotal"),
        b("TaxableAmount"),
    ],
    &[
        a("InvoiceLine"),
        a("TaxTotal"),
        a("TaxSubtotal"),
        b("TaxAmount"),
    ],
    &[a("TaxExchangeRate"), b("CalculationRate")],
];
