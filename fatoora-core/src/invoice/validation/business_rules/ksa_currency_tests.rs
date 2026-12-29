use super::{
    FailureKind, Limits,
    ksa_currency::{KsaCurrencyCheck as K, SPECIAL},
    xml::{CAC, CBC, UBL, XmlView},
};
fn view(body: &str) -> XmlView {
    XmlView::parse(
        &format!("<Invoice xmlns='{UBL}' xmlns:cac='{CAC}' xmlns:cbc='{CBC}'>{body}</Invoice>"),
        &Limits::default(),
    )
    .unwrap()
}
fn run(check: K, body: &str) -> Result<Vec<bool>, FailureKind> {
    let xml = view(body);
    check
        .contexts(&xml)?
        .into_iter()
        .map(|n| check.passes(&xml, n, &Default::default()))
        .collect()
}
#[test]
fn currency_membership_keeps_attribute_presence_and_source_contexts() {
    for (value, pass) in [
        ("SAR", true),
        (" SAR ", true),
        ("sar", false),
        ("", false),
        ("XXX", true),
        ("MRO", true),
        ("MRU", false),
    ] {
        assert_eq!(
            run(
                K::CurrencyCode,
                &format!("<cbc:DocumentCurrencyCode>{value}</cbc:DocumentCurrencyCode>")
            ),
            Ok(vec![pass])
        );
        assert_eq!(
            run(
                K::CurrencyCode,
                &format!(
                    "<cac:LegalMonetaryTotal><cbc:PayableRoundingAmount currencyID='{value}'>0</cbc:PayableRoundingAmount></cac:LegalMonetaryTotal>"
                )
            ),
            Ok(vec![pass])
        );
    }
    assert_eq!(
        run(
            K::CurrencyCode,
            "<cac:LegalMonetaryTotal><cbc:PayableRoundingAmount>0</cbc:PayableRoundingAmount></cac:LegalMonetaryTotal><cbc:TaxCurrencyCode>BAD</cbc:TaxCurrencyCode>"
        ),
        Ok(vec![])
    );
    let xml = view(
        "<cac:InvoiceLine><cac:TaxTotal><cac:TaxSubtotal><cbc:TaxAmount currencyID='BAD'>0</cbc:TaxAmount></cac:TaxSubtotal></cac:TaxTotal></cac:InvoiceLine>",
    );
    let id = K::CurrencyCode.contexts(&xml).unwrap()[0];
    assert!(K::CurrencyCode.location(&xml, id).ends_with("/@currencyID"));
}
#[test]
fn amount_currency_needs_an_attribute_and_one_document_currency() {
    assert_eq!(
        run(K::AmountCurrency, "<cbc:Amount>0</cbc:Amount>"),
        Ok(vec![false])
    );
    assert_eq!(
        run(
            K::AmountCurrency,
            "<cbc:DocumentCurrencyCode>SAR</cbc:DocumentCurrencyCode><cbc:DocumentCurrencyCode>SAR</cbc:DocumentCurrencyCode><cbc:Amount currencyID='SAR'>0</cbc:Amount>"
        ),
        Err(FailureKind::Cardinality)
    );
    // A document TaxTotal's TaxAmount is exempt from this amount-currency rule.
    assert_eq!(
        run(
            K::AmountCurrency,
            "<cac:TaxTotal><cbc:TaxAmount currencyID='BAD'>1</cbc:TaxAmount></cac:TaxTotal>"
        ),
        Ok(vec![])
    );
}
/// The three rules that compare a code with the currency of the invoice.
fn compare(currency: &str, code: &str) -> [Result<bool, FailureKind>; 3] {
    [
        (
            K::AmountCurrency,
            "DocumentCurrencyCode",
            format!("<cbc:Amount currencyID='{code}'>0</cbc:Amount>"),
        ),
        (
            K::ExchangeSource,
            "DocumentCurrencyCode",
            format!("<cac:TaxExchangeRate><cbc:SourceCurrencyCode>{code}</cbc:SourceCurrencyCode></cac:TaxExchangeRate>"),
        ),
        (
            K::ExchangeTarget,
            "TaxCurrencyCode",
            format!("<cac:TaxExchangeRate><cbc:TargetCurrencyCode>{code}</cbc:TargetCurrencyCode></cac:TaxExchangeRate>"),
        ),
    ]
    .map(|(check, field, body)| {
        // The exchange rules run on both currencies, with the same result.
        let other = if field == "TaxCurrencyCode" {
            "DocumentCurrencyCode"
        } else {
            "TaxCurrencyCode"
        };
        let results = run(
            check,
            &format!("<cbc:{field}>{currency}</cbc:{field}><cbc:{other}>EUR</cbc:{other}>{body}"),
        )?;
        assert!(results.iter().all(|r| *r == results[0]));
        Ok(results[0])
    })
}
#[test]
fn a_code_is_a_part_of_the_currency() {
    for (currency, code, pass) in [
        ("SAR", "SAR", true),
        (" SAR ", "SAR", true),
        ("USD", "USD", true),
        ("SAR", "S", true),
        ("SAR", "AR", true),
        ("SAR", "USD", false),
        ("SAR", "SARX", false),
        ("SAR", "sar", false),
        ("SAR", " SAR ", false),
        ("SAR", "S R", false),
        ("SAR", " ", false),
        ("SAR", "SAR/USD", false),
        ("SAR", "\u{0631}", false),
        ("\u{0631}\u{0633}", "\u{0633}", true),
    ] {
        assert_eq!(
            compare(currency, code),
            [Ok(pass), Ok(pass), Ok(pass)],
            "{currency:?} / {code:?}"
        );
    }
    // An amount needs a code. An empty field of the exchange rate counts as absent.
    assert_eq!(compare("SAR", ""), [Ok(false), Ok(true), Ok(true)]);
}
#[test]
fn a_code_with_a_character_of_a_regular_expression_is_refused() {
    let refused = [Ok(false), Ok(false), Ok(false)];
    assert_eq!(SPECIAL.iter().collect::<String>(), r"\|.?*+(){}[]^$");
    for c in SPECIAL {
        for code in [format!("{c}"), format!("S{c}"), format!("{c}SAR")] {
            // Also if the currency has the same text.
            for currency in ["SAR", code.as_str()] {
                assert_eq!(compare(currency, &code), refused, "{currency:?} / {code:?}");
            }
        }
    }
    // Valid expressions that match SAR, then the four invalid ones of the SDK evidence.
    for code in [
        "S.R", ".*", "USD|SAR", "^SAR$", "[A-Z]{3}", "[", "S++", r"(S)\2", "(?=SAR)",
    ] {
        assert_eq!(compare("SAR", code), refused, "{code:?}");
    }
}
#[test]
fn a_very_long_currency_stops_the_check() {
    assert_eq!(
        compare(&"S".repeat(4096), "S"),
        [Ok(true), Ok(true), Ok(true)]
    );
    // A code has no limit, and a longer one than the currency gives the finding.
    let refused = [Ok(false), Ok(false), Ok(false)];
    assert_eq!(compare("SAR", &"SAR".repeat(5000)), refused);
    let limit = || Err(FailureKind::Limit("currency bytes"));
    assert_eq!(compare(&"S".repeat(4097), "S"), [limit(), limit(), limit()]);
}
#[test]
fn exchange_requirements_repeat_on_each_source_context() {
    let currencies = "<cbc:DocumentCurrencyCode>SAR</cbc:DocumentCurrencyCode><cbc:TaxCurrencyCode>SAR</cbc:TaxCurrencyCode>";
    for (body, pass) in [
        ("", true),
        ("<cac:TaxExchangeRate/>", false),
        (
            "<cac:TaxExchangeRate><cbc:SourceCurrencyCode> </cbc:SourceCurrencyCode><cbc:TargetCurrencyCode> </cbc:TargetCurrencyCode><cbc:CalculationRate> </cbc:CalculationRate></cac:TaxExchangeRate>",
            true,
        ),
    ] {
        assert_eq!(
            run(K::ExchangeFields, &format!("{currencies}{body}")),
            Ok(vec![pass; if body.is_empty() { 2 } else { 3 }])
        );
    }
    for (check, field) in [
        (K::ExchangeSource, "SourceCurrencyCode"),
        (K::ExchangeTarget, "TargetCurrencyCode"),
    ] {
        for (value, pass) in [("S", true), ("SAR", true), ("USD", false), ("", true)] {
            assert_eq!(
                run(
                    check,
                    &format!(
                        "{currencies}<cac:TaxExchangeRate><cbc:{field}>{value}</cbc:{field}></cac:TaxExchangeRate>"
                    )
                ),
                Ok(vec![pass; 3])
            );
        }
    }
    for (value, pass) in [
        ("12345678901234", true),
        ("123456789012345", false),
        (" 1.23 ", true),
        ("", true),
    ] {
        assert_eq!(
            run(
                K::ExchangeRateLength,
                &format!(
                    "{currencies}<cac:TaxExchangeRate><cbc:CalculationRate>{value}</cbc:CalculationRate></cac:TaxExchangeRate>"
                )
            ),
            Ok(vec![pass; 3])
        );
    }
}
#[test]
fn boolean_comparisons_cast_xml_booleans_and_reject_bad_lexical_values() {
    for value in ["true", "false", "1", "0", " true "] {
        assert_eq!(
            run(
                K::Boolean,
                &format!(
                    "<cac:AllowanceCharge><cbc:ChargeIndicator>{value}</cbc:ChargeIndicator></cac:AllowanceCharge>"
                )
            ),
            Ok(vec![true])
        );
    }
    for value in ["True", "", "yes"] {
        assert_eq!(
            run(
                K::Boolean,
                &format!(
                    "<cac:AllowanceCharge><cbc:ChargeIndicator>{value}</cbc:ChargeIndicator></cac:AllowanceCharge>"
                )
            ),
            Err(FailureKind::InvalidBoolean)
        );
    }
}
#[test]
fn nonnegative_amounts_preserve_double_comparison_and_outside_scope_exception() {
    for (value, result) in [
        ("", Ok(true)),
        ("0", Ok(true)),
        ("-0", Ok(true)),
        ("1e2", Ok(true)),
        ("INF", Ok(true)),
        ("NaN", Ok(false)),
        ("-1", Ok(false)),
        ("bad", Err(FailureKind::InvalidDouble)),
    ] {
        assert_eq!(
            run(
                K::Nonnegative,
                &format!(
                    "<cac:InvoiceLine><cac:Price><cbc:PriceAmount>{value}</cbc:PriceAmount></cac:Price></cac:InvoiceLine>"
                )
            ),
            result.map(|v| vec![v])
        );
    }
    for (code, expected) in [("O", vec![]), (" O ", vec![]), ("S", vec![false])] {
        assert_eq!(
            run(
                K::Nonnegative,
                &format!(
                    "<cac:TaxTotal><cac:TaxSubtotal><cbc:TaxableAmount>-1</cbc:TaxableAmount><cac:TaxCategory><cbc:ID>{code}</cbc:ID></cac:TaxCategory></cac:TaxSubtotal></cac:TaxTotal>"
                )
            ),
            Ok(expected)
        );
    }
    assert_eq!(
        run(
            K::Nonnegative,
            "<cac:LegalMonetaryTotal><cbc:PayableAmount>-1</cbc:PayableAmount><cbc:PayableRoundingAmount>-1</cbc:PayableRoundingAmount></cac:LegalMonetaryTotal><cac:InvoiceLine><cbc:LineExtensionAmount>-1</cbc:LineExtensionAmount></cac:InvoiceLine>"
        ),
        Ok(vec![])
    );
}
