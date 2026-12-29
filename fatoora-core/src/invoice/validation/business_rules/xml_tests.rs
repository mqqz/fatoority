use super::{
    EvaluationContext, FailureKind, Limits, evaluate, evaluate_matching,
    xml::{CBC, XmlView, normalize_space},
};

#[test]
fn xml_view_preserves_duplicates_namespaces_text_and_attributes() {
    let xml = format!(
        r#"<r xmlns:a="{CBC}" xmlns:b="{CBC}" xmlns:x="urn:other"><a:Amount currencyID="SAR" x:currencyID="USD"> 1.000&#x20;</a:Amount><b:Amount><![CDATA[2.00]]></b:Amount><x:Amount>3</x:Amount><a:Empty/><a:Mixed>A<x:part>B</x:part>C</a:Mixed></r>"#
    );
    let view = XmlView::parse(&xml, &Limits::default()).unwrap();
    let amounts = view.children(0, CBC, "Amount");
    assert_eq!(amounts.len(), 2);
    assert_eq!(view.node(amounts[0]).text, " 1.000 ");
    assert_eq!(view.node(amounts[1]).text, "2.00");
    assert_eq!(view.attribute(amounts[0], "", "currencyID"), Some("SAR"));
    assert_eq!(
        view.attribute(amounts[0], "urn:other", "currencyID"),
        Some("USD")
    );
    assert!(view.children(0, CBC, "Absent").is_empty());
    assert_eq!(view.node(view.children(0, CBC, "Empty")[0]).text, "");
    assert_eq!(view.node(view.children(0, CBC, "Mixed")[0]).text, "ABC");
    assert!(view.node(amounts[0]).location.ends_with("][1]"));
    assert!(view.node(amounts[1]).location.ends_with("][2]"));
    let renamed = xml
        .replace("<a:", "<z:")
        .replace("</a:", "</z:")
        .replace("xmlns:a=", "xmlns:z=");
    let renamed = XmlView::parse(&renamed, &Limits::default()).unwrap();
    assert_eq!(
        view.node(amounts[1]).location,
        renamed.node(amounts[1]).location
    );
    assert_eq!(normalize_space(" \tSAR\r\n "), "SAR");
    assert_eq!(normalize_space("\u{a0}SAR\u{a0}"), "\u{a0}SAR\u{a0}");
}

#[test]
fn parser_rejects_malformed_xml_and_external_resources() {
    for xml in [
        "<r>",
        "<r/><s/>",
        "<r><a></r>",
        "<r a='1' a='2'/>",
        "<r><unknown:node/></r>",
        "<r>&missing;</r>",
        "<r>&#0;</r>",
    ] {
        assert!(XmlView::parse(xml, &Limits::default()).is_err(), "{xml}");
    }
    for xml in [
        r#"<!DOCTYPE r SYSTEM "file:///etc/passwd"><r/>"#,
        r#"<!DOCTYPE r [<!ENTITY a "expanded">]><r>&a;</r>"#,
    ] {
        assert!(matches!(
            XmlView::parse(xml, &Limits::default()),
            Err(FailureKind::UnsupportedXml(_))
        ));
    }
    let literal = "<r><!-- <!DOCTYPE fake> --><![CDATA[<!DOCTYPE fake>]]></r>";
    assert!(XmlView::parse(literal, &Limits::default()).is_ok());
}

#[test]
fn parser_enforces_input_depth_node_and_materialization_limits() {
    let limits = Limits {
        xml_bytes: 3,
        ..Limits::default()
    };
    assert!(matches!(
        XmlView::parse("<r/>", &limits),
        Err(FailureKind::Limit(_))
    ));
    let limits = Limits {
        depth: 2,
        ..Limits::default()
    };
    assert!(XmlView::parse("<r><a/></r>", &limits).is_ok());
    assert!(matches!(
        XmlView::parse("<r><a><b/></a></r>", &limits),
        Err(FailureKind::Limit(_))
    ));
    let limits = Limits {
        elements: 2,
        ..Limits::default()
    };
    let view = XmlView::parse(
        "<r><!--keep--><a>text<![CDATA[ more]]></a><?keep yes?></r>",
        &limits,
    )
    .unwrap();
    assert_eq!(view.node(1).text, "text more");
    assert!(matches!(
        XmlView::parse("<r><a/><b/></r>", &limits),
        Err(FailureKind::Limit(_))
    ));
    let limits = Limits {
        dom_nodes: 3,
        ..Limits::default()
    };
    assert!(matches!(
        XmlView::parse("<r><a>text</a></r>", &limits),
        Err(FailureKind::Limit("XML DOM nodes"))
    ));
    let limits = Limits {
        retained_bytes: 2,
        ..Limits::default()
    };
    assert!(matches!(
        XmlView::parse("<r>abc</r>", &limits),
        Err(FailureKind::Limit(_))
    ));
}

#[test]
fn locations_resolve_to_original_nodes_with_namespace_aliases_and_quotes() {
    let input = r#"<r xmlns:a="urn:a'&quot;b" xmlns:b="urn:a'&quot;b"><a:n>first</a:n><b:n>second</b:n><n>third</n></r>"#;
    let view = XmlView::parse(input, &Limits::default()).unwrap();
    let document = roxmltree::Document::parse(input).unwrap();
    let expected_locations = [
        r#"/*[local-name()='r' and namespace-uri()=''][1]/*[local-name()='n' and namespace-uri()=concat('urn:a',"'",'"b')][1]"#,
        r#"/*[local-name()='r' and namespace-uri()=''][1]/*[local-name()='n' and namespace-uri()=concat('urn:a',"'",'"b')][2]"#,
        "/*[local-name()='r' and namespace-uri()=''][1]/*[local-name()='n' and namespace-uri()=''][1]",
    ];
    for ((id, original), expected) in view
        .node(0)
        .children
        .iter()
        .copied()
        .zip(
            document
                .root_element()
                .children()
                .filter(roxmltree::Node::is_element),
        )
        .zip(expected_locations)
    {
        assert_eq!(view.node(id).location, expected);
        assert_eq!(view.node(id).text, original.text().unwrap());
        assert_eq!(
            view.node(id).namespace,
            original.tag_name().namespace().unwrap_or_default()
        );
    }
    for input in [
        r#"<r xmlns:a="urn:a" xmlns:b="urn:a" a:x="1" b:x="2"/>"#,
        r#"<r unknown:a="1"/>"#,
        r#"<?xml version="1.0" encoding="ISO-8859-1"?><r/>"#,
    ] {
        assert!(
            XmlView::parse(input, &Limits::default()).is_err(),
            "{input}"
        );
    }
    let view = XmlView::parse(
        "<?xml version='1.0' encoding='UTF-8'?><r>عربي 💰\u{a0}</r>",
        &Limits::default(),
    )
    .unwrap();
    assert_eq!(view.node(0).text, "عربي 💰\u{a0}");
}

#[test]
fn direct_text_retains_xdm_text_boundaries_and_coalesces_cdata() {
    for (input, expected) in [
        ("<r>10</r>", vec!["10"]),
        ("<r>1<!-- separator -->0</r>", vec!["1", "0"]),
        ("<r>1<?separator value?>0</r>", vec!["1", "0"]),
        ("<r>1<empty/>0</r>", vec!["1", "0"]),
        ("<r>1<![CDATA[0]]>2<![CDATA[3]]></r>", vec!["1023"]),
        ("<r><![CDATA[1]]><![CDATA[0]]></r>", vec!["10"]),
        ("<r>1&#48;&amp;<![CDATA[2]]></r>", vec!["10&2"]),
        ("<r><![CDATA[]]>0<![CDATA[]]></r>", vec!["0"]),
        ("<r/>", vec![]),
        ("<r></r>", vec![]),
        ("<r><![CDATA[]]></r>", vec![]),
        ("<r><!-- comment --><?empty?><child/></r>", vec![]),
        ("<r> <![CDATA[\t]]></r>", vec![" \t"]),
    ] {
        let view = XmlView::parse(input, &Limits::default()).unwrap();
        assert_eq!(view.node(0).direct_text, expected, "{input}");
    }
    let view = XmlView::parse("<r>1<!-- separator -->0</r>", &Limits::default()).unwrap();
    assert_ne!(view.node(0).text, "0");
    assert!(view.node(0).direct_text.iter().any(|text| text == "0"));
}

#[test]
fn direct_text_excludes_descendants_without_changing_element_string_values() {
    let view = XmlView::parse(
        "<r>A<child>B<inner>C</inner>D</child>E<!-- boundary -->F</r>",
        &Limits::default(),
    )
    .unwrap();
    let child = view.children(0, "", "child")[0];
    let inner = view.children(child, "", "inner")[0];
    assert_eq!(view.node(0).direct_text, ["A", "E", "F"]);
    assert_eq!(view.node(child).direct_text, ["B", "D"]);
    assert_eq!(view.node(inner).direct_text, ["C"]);
    assert_eq!(view.node(0).text, "ABCDEF");
    assert_eq!(view.node(child).text, "BCD");
    assert_eq!(view.node(inner).text, "C");
}

#[test]
fn direct_text_counts_utf8_bytes_toward_retained_limit() {
    let input = "<r>ع<!-- split -->💰</r>";
    let view = XmlView::parse(input, &Limits::default()).unwrap();
    let root = view.node(0);
    let previous_bytes =
        root.name.len() + root.namespace.len() + root.location.len() + root.text.len();
    let retained_bytes = previous_bytes + "ع".len() + "💰".len();
    for limit in [previous_bytes, retained_bytes - 1] {
        let limits = Limits {
            retained_bytes: limit,
            ..Limits::default()
        };
        assert!(matches!(
            XmlView::parse(input, &limits),
            Err(FailureKind::Limit("XML retained bytes"))
        ));
    }
    let limits = Limits {
        retained_bytes,
        ..Limits::default()
    };
    let view = XmlView::parse(input, &limits).unwrap();
    assert_eq!(view.node(0).direct_text, ["ع", "💰"]);
}

/// The sample invoice with `count` more copies of the first element `name`.
fn repeated(name: &str, count: usize) -> String {
    let xml = include_str!("../../../../tests/fixtures/invoices/sample-simplified-invoice.xml");
    let (start, end) = (format!("<{name}"), format!("</{name}>"));
    let start = xml.find(&start).unwrap();
    let end = start + xml[start..].find(&end).unwrap() + end.len();
    let copies = xml[start..end].repeat(count);
    format!("{}{copies}{}", &xml[..start], &xml[start..])
}

fn evaluate_within(xml: &str, steps: usize) -> Result<(), FailureKind> {
    let context = EvaluationContext {
        instant: "2026-01-01T00:00:00Z".parse().unwrap(),
        limits: Limits {
            steps,
            ..Limits::default()
        },
    };
    evaluate(xml, &context)
        .map(|_| ())
        .map_err(|error| error.kind)
}

#[test]
fn rules_that_compare_all_elements_with_each_other_are_stopped() {
    let stopped = Err(FailureKind::Limit("rule steps"));
    // One rule selects its elements again for each type code.
    let types = repeated("cbc:InvoiceTypeCode", 5_000);
    let payments =
        "<cac:PaymentMeans><cbc:PaymentMeansCode>10</cbc:PaymentMeansCode></cac:PaymentMeans>";
    let both = types.replacen(
        "<cac:PaymentMeans>",
        &(payments.repeat(5_000) + "<cac:PaymentMeans>"),
        1,
    );
    assert_eq!(evaluate_within(&both, 1_000_000), stopped);
}

#[test]
fn a_long_currency_is_normalized_once() {
    let spaces = |name: &str, xml: &str| {
        let start = xml.find(&format!("<cbc:{name}>")).unwrap() + name.len() + 6;
        format!(
            "{}{}{}",
            &xml[..start],
            " ".repeat(1_000_000),
            &xml[start..]
        )
    };
    let xml = spaces("DocumentCurrencyCode", &repeated("cac:InvoiceLine", 2_000));
    assert_eq!(evaluate_within(&xml, Limits::default().steps / 4), Ok(()));
}

#[test]
fn sums_that_all_totals_share_are_calculated_once() {
    let most = Limits::default().steps;
    let long = format!(">1.{}<", "7".repeat(390));
    // Many totals next to many allowances and charges, and many currencies next to long totals.
    let xml = repeated("cac:AllowanceCharge", 1_000);
    let start = xml.find("<cac:LegalMonetaryTotal>").unwrap();
    let end = xml.find("</cac:LegalMonetaryTotal>").unwrap() + "</cac:LegalMonetaryTotal>".len();
    let totals = format!(
        "{}{}{}",
        &xml[..start],
        xml[start..end].repeat(1_000),
        &xml[end..]
    );
    let alone = |xml: &str, code: &str| {
        let context = EvaluationContext {
            instant: "2026-01-01T00:00:00Z".parse().unwrap(),
            limits: Limits {
                steps: most / 50,
                ..Limits::default()
            },
        };
        let result = evaluate_matching(xml, &context, |rule| rule.code == code);
        result.map(|_| ()).map_err(|error| error.kind)
    };
    for code in ["BR-CO-11", "BR-CO-12"] {
        assert_eq!(alone(&totals, code), Ok(()), "{code}");
    }
    let currencies = repeated("cbc:DocumentCurrencyCode", 1_000);
    let start = currencies.find("<cac:LegalMonetaryTotal>").unwrap();
    let (before, after) = currencies.split_at(start);
    let currencies = format!("{before}{}", after.replacen(">1.00<", &long, 1));
    assert_eq!(alone(&currencies, "BR-CO-15"), Ok(()));
}

#[test]
fn an_invoice_with_many_lines_needs_a_small_part_of_the_steps() {
    let most = Limits::default().steps;
    // As many lines as an invoice that is signed can have.
    let lines = repeated("cac:InvoiceLine", 2_000);
    assert_eq!(evaluate_within(&lines, most / 4), Ok(()));
    for name in ["cac:AllowanceCharge", "cac:PaymentMeans"] {
        assert_eq!(
            evaluate_within(&repeated(name, 5_000), most / 4),
            Ok(()),
            "{name}"
        );
    }
}

#[test]
fn a_whole_number_that_the_schema_check_refuses_is_a_limit_here_too() {
    let xml = format!("<r>{}</r>", "9".repeat(10_001));
    assert!(matches!(
        XmlView::parse(&xml, &Limits::default()),
        Err(FailureKind::Limit("digits of a whole number"))
    ));
}

#[test]
fn no_element_is_found_after_the_last_step() {
    let limits = Limits {
        steps: 6,
        ..Limits::default()
    };
    let view = XmlView::parse(&format!("<a xmlns=\"{CBC}\"><b/><b/></a>"), &limits).unwrap();
    assert_eq!(view.children(0, CBC, "b"), [1, 2]);
    assert_eq!(view.within_steps(Ok(1)), Ok(1));
    assert!(view.children(0, CBC, "b").is_empty());
    assert!(view.all(CBC, "b").is_empty());
    assert_eq!(view.elements().count(), 0);
    // The result of a rule that ran out of steps does not count, whatever it is.
    for result in [Ok(1), Err(FailureKind::Cardinality)] {
        let error = view.within_steps(result).unwrap_err();
        assert_eq!(error, FailureKind::Limit("rule steps"));
    }
}

#[test]
fn the_view_has_the_line_ends_that_xml_reads() {
    let xml = "<a>\r<b>1\r&amp;<!---->&#13;\r\n&lt;</b>\r\n</a>";
    let view = XmlView::parse(xml, &Limits::default()).unwrap();
    assert_eq!(view.node(0).text, "\n1\n&\r\n<\n");
    assert_eq!(view.node(1).direct_text, ["1\n&", "\r\n<"]);
    // The limit is for the bytes of the document, and not for what is left of them.
    let limits = Limits {
        xml_bytes: xml.len() - 1,
        ..Limits::default()
    };
    let error = XmlView::parse(xml, &limits).unwrap_err();
    assert_eq!(error, FailureKind::Limit("XML input bytes"));
}
