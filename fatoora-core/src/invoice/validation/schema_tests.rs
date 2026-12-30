use super::*;
use crate::invoice::xml::lexical::{MAX_INTEGER_DIGITS, MAX_WORDS};
const INVOICE: &str =
    include_str!("../../../tests/fixtures/invoices/sample-simplified-invoice.xml");
const CCT: &str = "urn:un:unece:uncefact:data:specification:CoreComponentTypeSchemaModule:2";
const CBC: &str = "urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2";

fn field(name: &str, attributes: &str, value: &str) -> String {
    format!("<cbc:{name} xmlns:cbc=\"{CBC}\" {attributes}>{value}</cbc:{name}>")
}

#[test]
fn decimal_families_preserve_lexical_and_content_constraints() {
    for (name, attrs) in [
        ("PayableAmount", "currencyID=\"SAR\""),
        ("GrossWeightMeasure", "unitCode=\"KGM\""),
        ("Percent", ""),
        ("InvoicedQuantity", "unitCode=\"PCE\""),
    ] {
        for value in [
            "10000000000000000000000000000000000000000",
            "0.00000000000000000000000000000000000000001",
            "+.5",
            "-0",
            "1.",
            " \t12.3\r\n",
            "1<![CDATA[.2]]>3",
            "&#49;.2",
        ] {
            assert!(
                validate(&field(name, attrs, value)).is_ok(),
                "{name}: {value}"
            );
        }
        for value in [
            "",
            " ",
            "+",
            ".",
            "1e40",
            "NaN",
            "INF",
            "1 2",
            "--1",
            "1.2.3",
            "١٢",
            "\u{a0}1",
            "<child>1</child>",
        ] {
            assert!(
                matches!(
                    validate(&field(name, attrs, value)),
                    Err(XmlValidationError::SchemaValidation { .. })
                ),
                "{name}: {value}"
            );
        }
    }
    assert!(validate(&field("PayableAmount", "", "1")).is_err());
    assert!(
        validate(&field(
            "PayableAmount",
            "currencyID=\"SAR\" unexpected=\"x\"",
            "1"
        ))
        .is_err()
    );
}

#[test]
fn effective_decimal_type_is_checked_under_wildcards() {
    let object = |value: &str| {
        format!(
            "<ds:Object xmlns:ds=\"http://www.w3.org/2000/09/xmldsig#\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" xmlns:cct=\"{CCT}\"><probe xmlns=\"urn:probe\" xsi:type=\"cct:QuantityType\">{value}</probe></ds:Object>"
        )
    };
    assert!(validate(&object("10000000000000000000000000000000000000000")).is_ok());
    assert!(validate(&object("abc")).is_err());
    let string_override = format!(
        "<ds:XPath xmlns:ds=\"http://www.w3.org/2000/09/xmldsig#\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" xmlns:cct=\"{CCT}\" xsi:type=\"cct:QuantityType\">123</ds:XPath>"
    );
    let string_override = format!(
        "<ds:Transform xmlns:ds=\"http://www.w3.org/2000/09/xmldsig#\" Algorithm=\"urn:test\">{string_override}</ds:Transform>"
    );
    assert!(validate(&string_override).is_err());
    let invalid_override = field(
        "InvoicedQuantity",
        "xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" xmlns:xs=\"http://www.w3.org/2001/XMLSchema\" xsi:type=\"xs:string\"",
        "abc",
    );
    assert!(validate(&invalid_override).is_err());
}

#[test]
fn cached_schema_preserves_public_errors_and_fresh_run_state() {
    validate(INVOICE).unwrap();
    assert!(matches!(
        validate("<not-an-invoice/>"),
        Err(XmlValidationError::SchemaValidation { .. })
    ));
    assert!(matches!(
        validate("<Invoice"),
        Err(XmlValidationError::XmlParse { .. })
    ));
    validate(INVOICE).unwrap();
    for case in [
        "division-large-divisor",
        "division-large-divisor-no-zeros",
        "division-tiny-price",
    ] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "tests/fixtures/business-rules/ksa-arithmetic/cases/{case}/input.xml"
        ));
        validate(&std::fs::read_to_string(path).unwrap()).unwrap();
    }
}

#[test]
fn schema_loader_only_reads_embedded_resources() {
    assert!(!BundledLoader.can_load("https://example.org/schema.xsd"));
    assert!(!BundledLoader.can_load("/etc/passwd"));
    assert!(BundledLoader.load("/fatoora-ubl/../etc/passwd").is_err());
    assert!(
        BundledLoader
            .load("/fatoora-ubl/maindoc/UBL-Invoice-2.1.xsd")
            .is_ok()
    );
}

#[test]
fn decimal_descendant_of_unknown_lax_extension_is_checked() {
    let xml = format!(
        "<ds:Object xmlns:ds=\"http://www.w3.org/2000/09/xmldsig#\"><wrapper xmlns=\"urn:probe\">{}</wrapper></ds:Object>",
        field("InvoicedQuantity", "", "abc")
    );
    assert!(validate(&xml).is_err());
}

#[test]
fn certificate_serial_numbers_keep_existing_digit_string_constraint() {
    let serial = |value: &str| {
        format!(
            "<ds:X509Data xmlns:ds=\"http://www.w3.org/2000/09/xmldsig#\"><ds:X509IssuerSerial><ds:X509IssuerName>issuer</ds:X509IssuerName><ds:X509SerialNumber>{value}</ds:X509SerialNumber></ds:X509IssuerSerial></ds:X509Data>"
        )
    };
    assert!(validate(&serial(&"9".repeat(100))).is_ok());
    assert!(validate(&serial("1.5")).is_err());
}

#[test]
fn streaming_validator_rejects_parse_errors_and_missing_roots() {
    let prepared = Prepared::from_schema(compile().unwrap());
    for xml in ["<Invoice", "", "<!-- no root -->"] {
        for result in [prepared.validate(xml), validate(xml)] {
            assert!(
                matches!(result, Err(XmlValidationError::XmlParse { .. })),
                "{xml}"
            );
        }
    }
    prepared.validate(INVOICE).unwrap();
}

#[test]
fn base64_values_may_be_wrapped_in_lines() {
    let (before, rest) = INVOICE.split_once("<ds:X509Certificate>").unwrap();
    let (certificate, after) = rest.split_once('<').unwrap();
    let with = |value: &str| format!("{before}<ds:X509Certificate>{value}<{after}");
    validate(&with(&certificate.replace("MII", "MII\r\n  "))).unwrap();
    for invalid in [format!("{certificate}*"), format!("\u{a0}{certificate}")] {
        assert!(matches!(
            validate(&with(&invalid)),
            Err(XmlValidationError::SchemaValidation { .. })
        ));
    }
}

#[test]
fn only_xml_white_space_may_separate_elements() {
    let between = |text: &str| INVOICE.replacen("<cbc:UUID>", &format!("{text}<cbc:UUID>"), 1);
    validate(&between(" \t\r\n&#x20;")).unwrap();
    for text in ["\u{a0}", "&#xA0;", "\u{85}", "\u{2028}"] {
        assert!(
            matches!(
                validate(&between(text)),
                Err(XmlValidationError::SchemaValidation { .. })
            ),
            "{text:?}"
        );
    }
}

#[test]
fn xml_that_only_the_schema_reader_refuses_is_a_parse_error() {
    for xml in [
        INVOICE.replacen("<Invoice ", "<Invoice xmlns:p=\"\" ", 1),
        INVOICE.replacen("<cbc:UUID>", "<?a:b?><cbc:UUID>", 1),
    ] {
        assert_ne!(xml, INVOICE);
        let Err(XmlValidationError::XmlParse { message }) = validate(&xml) else {
            panic!("namespace and name rules belong to the XML syntax");
        };
        assert!(message.contains("not well-formed"), "{message}");
    }
}

#[test]
fn a_root_without_a_verdict_is_refused() {
    for validity in [None, Some(SchemaValidity::NotKnown)] {
        let Err(XmlValidationError::SchemaValidation { errors }) =
            validation_result(Ok((validity, None)), Vec::new())
        else {
            panic!("only a valid root counts as a valid document");
        };
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].message(), "document has no valid UBL root");
    }
}

#[test]
fn a_failed_completion_check_keeps_the_other_diagnostics() {
    let completion = xsd_schema::validation::error(
        "validation-resource-limit",
        "content model completion exceeded its execution limit",
        None,
    )
    .with_path("/Invoice");
    let invalid = xsd_schema::validation::error("cvc-datatype-valid", "invalid decimal", None);
    let Err(XmlValidationError::SchemaValidation { errors }) = validation_result(
        Ok((
            Some(SchemaValidity::Valid),
            Some(Diagnostic::from_schema(completion)),
        )),
        vec![Diagnostic::from_schema(invalid)],
    ) else {
        panic!("a failed completion check must refuse the document");
    };
    assert_eq!(errors.len(), 2);
    assert!(errors[0].message().contains("invalid decimal"));
    assert!(errors[1].message().contains("validation-resource-limit"));
    assert!(errors[1].message().contains("/Invoice"));
    assert_eq!(errors[1].severity(), Some(crate::DiagnosticSeverity::Error));
}

#[test]
fn cached_compilation_failure_is_reported_and_isolated_to_its_thread() {
    std::thread::spawn(|| {
        let failure = SchemaSetBuilder::with_loader(Box::new(BundledLoader))
            .add("", "/fatoora-ubl/missing.xsd")
            .and_then(|builder| builder.compile())
            .err()
            .expect("an unbundled schema must not compile")
            .to_string();
        SCHEMA.set(Some(Err(failure.clone())));
        for _ in 0..2 {
            let error = validate(INVOICE).unwrap_err();
            assert_eq!(error.kind(), crate::ErrorKind::Parse);
            let XmlValidationError::SchemaParse { errors } = error else {
                panic!("schema setup errors must preserve their public classification");
            };
            assert_eq!(errors.len(), 1);
            assert_eq!(errors[0].message(), failure);
        }
    })
    .join()
    .unwrap();
    validate(INVOICE).unwrap();
}

#[test]
fn bundled_schema_paths_ignore_host_drive_and_separator_spelling() {
    for (name, expected) in RESOURCES {
        let logical = format!("/fatoora-ubl/{name}");
        for location in [
            logical.clone(),
            format!("C:{logical}"),
            format!("Z:{logical}"),
            format!("D:{logical}").replace('/', "\\"),
        ] {
            assert!(BundledLoader.can_load(&location), "{location}");
            assert_eq!(resource_at(&location).unwrap().1, *expected);
            assert!(BundledLoader.load(&location).is_ok());
        }
    }
    for location in [
        "/other/maindoc/UBL-Invoice-2.1.xsd",
        r"C:\other\maindoc\UBL-Invoice-2.1.xsd",
        "C:fatoora-ubl/maindoc/UBL-Invoice-2.1.xsd",
        "file:///fatoora-ubl/maindoc/UBL-Invoice-2.1.xsd",
        "https://example.com/ubl/maindoc/UBL-Invoice-2.1.xsd",
        "//server/fatoora-ubl/maindoc/UBL-Invoice-2.1.xsd",
        "/fatoora-ubl/../maindoc/UBL-Invoice-2.1.xsd",
        "/fatoora-ubl/common/unknown.xsd",
    ] {
        assert!(!BundledLoader.can_load(location), "{location}");
        assert!(BundledLoader.load(location).is_err(), "{location}");
    }
}

#[test]
fn decimal_overrides_preserve_declared_type_and_attribute_constraints() {
    let xsi = "xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\"";
    let huge = "9".repeat(100);
    let same_type = format!("{xsi} currencyID=\"SAR\" xsi:type=\"cbc:PayableAmountType\"");
    validate(&field("PayableAmount", &same_type, &huge)).unwrap();
    for (name, attributes) in [
        (
            "PayableAmount",
            format!(
                "{xsi} xmlns:xs=\"http://www.w3.org/2001/XMLSchema\" currencyID=\"SAR\" xsi:type=\"xs:string\""
            ),
        ),
        (
            "PayableAmount",
            format!("{xsi} xmlns:cct=\"{CCT}\" currencyID=\"SAR\" xsi:type=\"cct:QuantityType\""),
        ),
        (
            "ID",
            format!("{xsi} xmlns:cct=\"{CCT}\" xsi:type=\"cct:QuantityType\""),
        ),
        ("PayableAmount", "cbc:currencyID=\"SAR\"".into()),
    ] {
        assert!(
            matches!(
                validate(&field(name, &attributes, &huge)),
                Err(XmlValidationError::SchemaValidation { .. })
            ),
            "{name}: {attributes}"
        );
    }
}

#[test]
fn numeric_types_keep_their_restrictions() {
    let object = |ty: &str, value: &str| {
        format!(
            "<ds:Object xmlns:ds=\"http://www.w3.org/2000/09/xmldsig#\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" xmlns:xs=\"http://www.w3.org/2001/XMLSchema\"><probe xmlns=\"urn:probe\" xsi:type=\"xs:{ty}\">{value}</probe></ds:Object>"
        )
    };
    for (ty, valid, invalid) in [
        ("unsignedByte", "255", "256"),
        ("unsignedByte", "0", "-1"),
        ("positiveInteger", "1", "0"),
        ("integer", "123", "1.5"),
        ("decimal", "1.5", "1e2"),
    ] {
        validate(&object(ty, valid)).unwrap();
        assert!(
            matches!(
                validate(&object(ty, invalid)),
                Err(XmlValidationError::SchemaValidation { .. })
            ),
            "{ty}: {invalid}"
        );
    }
}

#[test]
fn invoice_order_cardinality_and_namespaces_are_checked() {
    validate(INVOICE).unwrap();
    let document = roxmltree::Document::parse(INVOICE).unwrap();
    let range = |name: &str| {
        document
            .root_element()
            .children()
            .find(|node| node.has_tag_name((CBC, name)))
            .unwrap()
            .range()
    };
    let issue_date = range("IssueDate");
    let id = range("ID");
    let uuid = range("UUID");
    let mut reordered = INVOICE.to_owned();
    reordered.replace_range(uuid.clone(), &INVOICE[id.clone()]);
    reordered.replace_range(id.clone(), &INVOICE[uuid]);
    let replace = |range: std::ops::Range<usize>, replacement: &str| {
        let mut xml = INVOICE.to_owned();
        xml.replace_range(range, replacement);
        xml
    };
    for xml in [
        replace(issue_date.clone(), ""),
        replace(issue_date.clone(), &INVOICE[issue_date.clone()].repeat(2)),
        replace(
            id,
            "<wrong:ID xmlns:wrong=\"urn:wrong\">SME00010</wrong:ID>",
        ),
        reordered,
        INVOICE.replace(
            "currencyID=\"SAR\">231.15</cbc:PayableAmount>",
            ">231.15</cbc:PayableAmount>",
        ),
    ] {
        assert_ne!(xml, INVOICE);
        assert!(matches!(
            validate(&xml),
            Err(XmlValidationError::SchemaValidation { .. })
        ));
    }
    // Prefix spelling may change while expanded names stay the same.
    validate(
        &INVOICE
            .replace("xmlns:cbc=", "xmlns:basic=")
            .replace("cbc:", "basic:"),
    )
    .unwrap();
}

#[test]
fn extension_wildcard_boundaries_are_checked() {
    const EXT: &str = "urn:oasis:names:specification:ubl:schema:xsd:CommonExtensionComponents-2";
    let content = |child: &str| {
        format!("<ext:ExtensionContent xmlns:ext=\"{EXT}\">{child}</ext:ExtensionContent>")
    };
    validate(&content("<probe xmlns=\"urn:probe\"/>")).unwrap();
    validate(&content(&field(
        "PayableAmount",
        "currencyID=\"SAR\"",
        &"9".repeat(100),
    )))
    .unwrap();
    for child in [
        "".to_owned(),
        "<probe xmlns=\"urn:probe\"/><second xmlns=\"urn:probe\"/>".into(),
        "<ext:Unknown/>".into(),
        field("PayableAmount", "currencyID=\"SAR\"", "1e100"),
        field("PayableAmount", "", "123"),
    ] {
        assert!(
            matches!(
                validate(&content(&child)),
                Err(XmlValidationError::SchemaValidation { .. })
            ),
            "{child}"
        );
    }
}

#[test]
fn idle_schema_sets_are_reused_up_to_the_limit() {
    let idle = IdleSchemas::new();
    assert!(idle.take().is_none());
    idle.put(compile().unwrap(), 1);
    idle.put(compile().unwrap(), 1);
    let reused = Prepared::from_schema(idle.take().expect("kept below the limit"));
    assert!(idle.take().is_none(), "a full pool drops the schema set");
    // Neither results nor errors carry over between documents or owners.
    for _ in 0..2 {
        reused.validate(INVOICE).unwrap();
        assert!(reused.validate("<Invoice/>").is_err());
    }
    idle.put(reused.into_owner(), 1);
    let next_owner = Prepared::from_schema(idle.take().unwrap());
    next_owner.validate(INVOICE).unwrap();
}

#[test]
fn a_released_schema_set_goes_to_the_next_owner() {
    static POOL: IdleSchemas = IdleSchemas::new();
    let first = ThreadSchema::acquire(&POOL).unwrap();
    first.validate(INVOICE).unwrap();
    assert!(POOL.take().is_none(), "a set in use is not idle");
    drop(first);

    let second = ThreadSchema::acquire(&POOL).unwrap();
    assert!(POOL.take().is_none(), "the idle set was taken over");
    second.validate(INVOICE).unwrap();
    assert!(second.validate("<Invoice/>").is_err());
    drop(second);
    assert!(POOL.take().is_some(), "the set is idle again");
}

fn object(content: &str) -> String {
    format!(
        "<ds:Object xmlns:ds=\"http://www.w3.org/2000/09/xmldsig#\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" xmlns:xs=\"http://www.w3.org/2001/XMLSchema\">{content}</ds:Object>"
    )
}

#[test]
fn a_whole_number_has_a_most_digits() {
    let integer = |value: &str| object(&format!("<q xsi:type=\"xs:integer\">{value}</q>"));
    let most = "9".repeat(MAX_INTEGER_DIGITS);
    validate(&integer(&format!(" -{most}\n"))).unwrap();
    let above = |value: &str| {
        let Err(XmlValidationError::XmlParse { message }) = validate(value) else {
            panic!("a number above the limit was not refused");
        };
        assert_eq!(message, "XML capacity exceeded: digits of a whole number");
    };
    above(&integer(&format!("{most}9")));
    above(&integer(&format!("9<!---->{most}")));
    above(&integer(&format!("&#57;<![CDATA[{most}]]>")));
    // The type of an element can also come from its name.
    above(&object(&format!(
        "<ds:X509SerialNumber>{most}9</ds:X509SerialNumber>"
    )));
    // Other values are not whole numbers, and take linear time.
    validate(&object(&format!(
        "<q xsi:type=\"xs:decimal\">{most}9.5</q>"
    )))
    .unwrap();
}

#[test]
fn an_embedded_document_of_several_megabytes_is_accepted() {
    use base64ct::{Base64, Encoding};
    // The digits of this Base64 make up a third of it, in long runs.
    let zeros = Base64::encode_string(&vec![0xd3; 5 * 1024 * 1024]);
    let mixed: Vec<u8> = (0..5 * 1024 * 1024_u32).map(|i| (i % 251) as u8).collect();
    for content in [zeros, Base64::encode_string(&mixed)] {
        let (before, rest) = INVOICE
            .split_once("<cac:AdditionalDocumentReference>")
            .unwrap();
        let xml = format!(
            "{before}<cac:AdditionalDocumentReference><cbc:ID>PDF</cbc:ID><cac:Attachment><cbc:EmbeddedDocumentBinaryObject mimeCode=\"application/pdf\">{content}</cbc:EmbeddedDocumentBinaryObject></cac:Attachment></cac:AdditionalDocumentReference><cac:AdditionalDocumentReference>{rest}"
        );
        validate(&xml).unwrap();
    }
}

const STOPPED: &str = "The schema check stopped here: too many errors";

#[test]
fn the_words_of_values_that_state_their_type_are_limited() {
    let list = |words: usize| {
        object(&format!(
            "<q xsi:type=\"xs:NMTOKENS\">{}</q>",
            "a ".repeat(words)
        ))
    };
    validate(&list(MAX_WORDS)).unwrap();
    let refused = |xml: &str| {
        let Err(XmlValidationError::XmlParse { message }) = validate(xml) else {
            panic!("more words than the limit were not refused");
        };
        assert_eq!(
            message,
            "XML capacity exceeded: words of values that state their type"
        );
    };
    refused(&list(MAX_WORDS + 1));
    // The limit is for all values of the document together.
    let half = format!(
        "<q xsi:type=\"xs:NMTOKENS\">{}</q>",
        "a ".repeat(MAX_WORDS / 2)
    );
    validate(&object(&half.repeat(2))).unwrap();
    refused(&object(&half.repeat(3)));
    // Spaces are no words, a comment does not end one, and a long text of an invoice has no type.
    let one = format!(
        "<q xsi:type=\"xs:token\">{0}a<!---->b{0}</q>",
        " ".repeat(MAX_WORDS)
    );
    validate(&object(&one)).unwrap();
    let words = "word ".repeat(MAX_WORDS + 1);
    validate(&field("Note", "", &words)).unwrap();
}

#[test]
fn each_event_with_an_error_can_stop_the_check() {
    /// Counts the errors that the validator reports, and asks to stop at the first one.
    struct Count<'a>(&'a Cell<usize>, &'a Cell<bool>);
    impl ValidationSink for Count<'_> {
        fn on_error(&mut self, _: ValidationError) {
            self.0.set(self.0.get() + 1);
            self.1.set(true);
        }
        fn on_warning(&mut self, _: ValidationWarning) {
            panic!("nobody reads the warnings");
        }
    }
    let attributes: String = (0..50).map(|i| format!(" a{i}=''")).collect();
    let empty = "xsi:type=\"ds:TransformsType\"";
    let prepared = Prepared::from_schema(compile().unwrap());
    let errors = |content: &str| {
        let xml = object(content);
        lexical::document(&xml).unwrap();
        let (count, full) = (Cell::new(0), Cell::new(false));
        let stopped = prepared.with_dependent(|schema, validator| {
            let mut runtime = validator.start_run(Count(&count, &full));
            let handler = &mut StopWhenFull(&full);
            drive_quick_xml_with_bytes(xml.as_bytes(), &mut runtime, schema, handler).is_err()
        });
        (count.get(), stopped)
    };
    for content in [
        format!("<q {empty}>{}</q>", "<![CDATA[x]]>".repeat(50)),
        format!("<q {empty}>{}</q>", "x<!---->".repeat(50)),
        format!("<q {empty}>{}</q>", "&#120;<?p?>".repeat(50)),
        format!(
            "<ds:SignatureProperties xsi:nil=\"true\">{}</ds:SignatureProperties>",
            " <!---->".repeat(50)
        ),
        format!("<ds:Transform Algorithm='a'{attributes}/>"),
        "<ds:Transform/>".repeat(50),
        "<q xsi:type=\"xs:int\"/>".repeat(50),
        "<q xsi:type=\"xs:unknown\"/>".repeat(50),
        format!("<ds:Transforms>{}</ds:Transforms>", "<q/>".repeat(50)),
    ] {
        let (count, stopped) = errors(&content);
        assert!(stopped && count <= 2, "{count} errors: {content}");
    }
    // Valid, but with a warning that no longer costs anything.
    let long = "9".repeat(40);
    assert_eq!(
        errors(&format!("<q xsi:type=\"xs:decimal\">{long}</q>")),
        (0, false)
    );
}

#[test]
fn the_check_stops_after_too_many_errors() {
    let errors = |xml: &str| match validate(xml) {
        Err(XmlValidationError::SchemaValidation { errors }) => errors,
        other => panic!("{other:?}"),
    };
    let invalid = "<q xsi:type=\"xs:int\"/>";
    assert_eq!(
        errors(&object(&invalid.repeat(MAX_ERRORS - 1))).len(),
        MAX_ERRORS - 1
    );
    let stopped = errors(&object(&invalid.repeat(MAX_ERRORS + 1)));
    assert_eq!(stopped.len(), MAX_ERRORS + 1);
    let last = stopped.last().unwrap();
    assert_eq!(last.message(), STOPPED);
    assert_eq!(last.severity(), Some(crate::DiagnosticSeverity::Fatal));

    // References to IDs are only checked at the end.
    let dangling = "<q xsi:type=\"xs:IDREF\">a</q>".repeat(MAX_ERRORS + 1);
    assert_eq!(errors(&object(&dangling)).len(), MAX_ERRORS + 1);

    // Long messages reach the limit in bytes first.
    let name = "n".repeat(1024 * 1024);
    let long = errors(&object(&format!(
        "<{name}>{}</{name}>",
        invalid.repeat(100)
    )));
    assert_eq!(long.len(), 9);
    assert_eq!(long[8].message(), STOPPED);
}

#[test]
fn names_of_documents_do_not_fill_the_memory() {
    static POOL: IdleSchemas = IdleSchemas::new();
    let names = |document: usize| {
        let elements: String = (0..7)
            .map(|i| format!("<n{document}-{i}{}/>", "n".repeat(1024 * 1024)))
            .collect();
        object(&elements)
    };
    let schema = ThreadSchema::acquire(&POOL).unwrap();
    for document in 0..5 {
        assert!(!schema.is_full());
        schema.validate(&names(document)).unwrap();
    }
    assert!(schema.is_full());
    drop(schema);
    assert!(POOL.take().is_none(), "a full schema set is not used again");

    for document in 0..12 {
        validate(&names(document)).unwrap();
        SCHEMA.with_borrow(|cache| {
            assert!(!matches!(cache, Some(Ok(schema)) if schema.is_full()));
        });
    }
    validate(INVOICE).unwrap();
}
