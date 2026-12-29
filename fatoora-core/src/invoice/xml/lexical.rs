//! Bounded lexical policy only; semantic selection belongs to `nav`.
use quick_xml::{events::Event, name::ResolveResult, reader::NsReader};
use std::borrow::Cow;

/// Decode XML base64Binary with bounded input and decoded sizes.
pub(crate) fn decode_base64(value: &str, maximum: usize) -> Result<Vec<u8>, &'static str> {
    use base64ct::{Base64, Encoding};
    if value.len() > maximum.saturating_mul(2) {
        return Err("Encoded value exceeds the profile limit");
    }
    let compact: String = value
        .chars()
        .filter(|c| !matches!(c, ' ' | '\t' | '\r' | '\n'))
        .collect();
    let bytes = Base64::decode_vec(&compact).map_err(|_| "Invalid base64 value")?;
    if bytes.len() > maximum {
        return Err("Decoded value exceeds the profile limit");
    }
    Ok(bytes)
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum XmlError {
    #[error("invalid XML: {0}")]
    InvalidXml(String),
    #[error("unsupported XML: {0}")]
    UnsupportedXml(String),
    #[error("XML capacity exceeded: {0}")]
    Limit(&'static str),
}

pub(crate) const LIMIT_BYTES: &str = "XML input bytes";
pub(crate) const LIMIT_ELEMENTS: &str = "XML nodes";
pub(crate) const LIMIT_NODES: &str = "XML DOM nodes";
pub(crate) const LIMIT_DEPTH: &str = "XML depth";
pub(crate) const LIMIT_ATTRIBUTES: &str = "XML attributes";
pub(crate) const LIMIT_ELEMENT_ATTRIBUTES: &str = "XML attributes of one element";
pub(crate) const LIMIT_NAMESPACES: &str = "XML namespaces in scope of all elements";
pub(crate) const LIMIT_INTEGER_DIGITS: &str = "digits of a whole number";
pub(crate) const LIMIT_WORDS: &str = "words of values that state their type";

pub(crate) const MAX_ELEMENTS: usize = 100_000;
pub(crate) const MAX_DEPTH: usize = 128;
pub(crate) const MAX_ATTRIBUTES: usize = 200_000;
/// The parser gets slower with the attributes of one element.
pub(crate) const MAX_ELEMENT_ATTRIBUTES: usize = 256;
/// The schema validator is slow for long whole numbers. The name of an element does not say
/// which values are.
pub(crate) const MAX_INTEGER_DIGITS: usize = 10_000;
/// The schema validator keeps each word of a list. Only a value that states its type with
/// `xsi:type` can be one: the bundled schemas have no lists.
pub(crate) const MAX_WORDS: usize = 1_000_000;
/// The namespaces in scope, counted again at each element, and again for each further
/// declaration or prefixed attribute of the element. This allows 15 namespaces with the most elements, or 250
/// with 6,000.
pub(crate) const MAX_NAMESPACE_COPIES: usize = 1_500_000;
/// A longer namespace declaration counts once for each piece of this length.
pub(crate) const NAMESPACE_COPY_BYTES: usize = 100;
/// Namespace declarations in scope. quick-xml allows 128 by default, which is less than other
/// software may write, and few enough that nested elements reach it before `MAX_DEPTH`.
const MAX_NAMESPACES: usize = 1024;

pub(crate) struct XmlLimits {
    pub xml_bytes: usize,
    pub elements: usize,
    pub dom_nodes: u32,
    pub depth: usize,
}
impl Default for XmlLimits {
    fn default() -> Self {
        Self {
            xml_bytes: super::constants::MAX_XML_DOCUMENT_BYTES,
            elements: MAX_ELEMENTS,
            dom_nodes: 400_000,
            depth: MAX_DEPTH,
        }
    }
}

/// `input` with the line ends that XML reads: CR and CRLF are LF. The parser keeps some CRs,
/// which `nav::content` otherwise corrects for each element that it reads.
pub(crate) fn with_line_feeds<'a>(
    input: &'a str,
    limits: &XmlLimits,
) -> Result<Cow<'a, str>, XmlError> {
    if input.len() > limits.xml_bytes {
        return Err(XmlError::Limit(LIMIT_BYTES));
    }
    Ok(normalize_eols(input))
}

pub(crate) fn normalize_eols(value: &str) -> Cow<'_, str> {
    if value.contains('\r') {
        value.replace("\r\n", "\n").replace('\r', "\n").into()
    } else {
        value.into()
    }
}

pub(crate) fn document(input: &str) -> Result<roxmltree::Document<'_>, XmlError> {
    document_with_limits(input, &XmlLimits::default())
}

pub(crate) fn document_with_limits<'a>(
    input: &'a str,
    limits: &XmlLimits,
) -> Result<roxmltree::Document<'a>, XmlError> {
    preflight(input, limits)?;
    roxmltree::Document::parse_with_options(
        input,
        roxmltree::ParsingOptions {
            nodes_limit: limits.dom_nodes,
            ..Default::default()
        },
    )
    .map_err(|e| match e {
        roxmltree::Error::NodesLimitReached => XmlError::Limit(LIMIT_NODES),
        _ => XmlError::InvalidXml(e.to_string()),
    })
}

pub(crate) fn preflight(input: &str, limits: &XmlLimits) -> Result<(), XmlError> {
    if input.len() > limits.xml_bytes {
        return Err(XmlError::Limit(LIMIT_BYTES));
    }
    let mut reader = NsReader::from_str(input);
    reader.config_mut().check_comments = true;
    reader
        .resolver_mut()
        .set_max_namespace_bindings(MAX_NAMESPACES);
    let mut depth = 0usize;
    let mut nodes = 0usize;
    let mut attributes = 0usize;
    let mut namespace_copies = 0usize;
    // What the namespaces in scope count, for each open element.
    let mut scopes = vec![0usize];
    loop {
        let (namespace, event) = reader
            .read_resolved_event()
            .map_err(|e| XmlError::InvalidXml(e.to_string()))?;
        if matches!(namespace, ResolveResult::Unknown(_)) {
            return Err(XmlError::InvalidXml("undeclared element prefix".into()));
        }
        let empty = matches!(event, Event::Empty(_));
        match event {
            Event::DocType(_) => {
                return Err(XmlError::UnsupportedXml("DTD declarations".into()));
            }
            Event::Start(element) | Event::Empty(element) => {
                nodes += 1;
                if nodes > limits.elements {
                    return Err(XmlError::Limit(LIMIT_ELEMENTS));
                }
                if depth + 1 > limits.depth.min(MAX_DEPTH) {
                    return Err(XmlError::Limit(LIMIT_DEPTH));
                }
                let mut in_scope = scopes[depth];
                let mut own = 0usize;
                let mut searches = 0usize;
                let mut names = Vec::new();
                for attr in element.attributes() {
                    let attr = attr.map_err(|e| XmlError::InvalidXml(e.to_string()))?;
                    let key = attr.key.as_ref();
                    searches += usize::from(key == "xmlns" || key.contains(':'));
                    if key == "xmlns" || key.starts_with("xmlns:") {
                        in_scope += (key.len() + attr.value.len()).div_ceil(NAMESPACE_COPY_BYTES);
                        continue;
                    }
                    own += 1;
                    if own > MAX_ELEMENT_ATTRIBUTES {
                        return Err(XmlError::Limit(LIMIT_ELEMENT_ATTRIBUTES));
                    }
                    let (namespace, name) = reader.resolver().resolve_attribute(attr.key);
                    let namespace = match namespace {
                        ResolveResult::Bound(ns) => ns.into_inner(),
                        ResolveResult::Unbound => "",
                        ResolveResult::Unknown(_) => {
                            return Err(XmlError::InvalidXml("undeclared attribute prefix".into()));
                        }
                    };
                    names.push((name.into_inner(), namespace));
                }
                attributes += own;
                if attributes > MAX_ATTRIBUTES {
                    return Err(XmlError::Limit(LIMIT_ATTRIBUTES));
                }
                namespace_copies = namespace_copies.saturating_add(in_scope * searches.max(1));
                if namespace_copies > MAX_NAMESPACE_COPIES {
                    return Err(XmlError::Limit(LIMIT_NAMESPACES));
                }
                // The local names come first, so that a long namespace is seldom compared.
                names.sort_unstable();
                if names.windows(2).any(|pair| pair[0] == pair[1]) {
                    return Err(XmlError::InvalidXml(
                        "duplicate expanded attribute name".into(),
                    ));
                }
                if !empty {
                    depth += 1;
                    scopes.push(in_scope);
                }
            }
            Event::End(_) => {
                depth = depth
                    .checked_sub(1)
                    .ok_or_else(|| XmlError::InvalidXml("unexpected closing tag".into()))?;
                scopes.pop();
            }
            Event::Decl(decl) => {
                // roxmltree deliberately leaves declaration values partly unchecked.
                let start = quick_xml::events::BytesStart::from_content(&*decl, 3);
                let mut last = 0;
                for attr in start.attributes() {
                    let attr = attr.map_err(|e| XmlError::InvalidXml(e.to_string()))?;
                    let rank = match attr.key.as_ref() {
                        "version" => 1,
                        "encoding" => 2,
                        "standalone" if matches!(attr.value.as_ref(), "yes" | "no") => 3,
                        _ => {
                            return Err(XmlError::InvalidXml(
                                "invalid XML declaration attribute".into(),
                            ));
                        }
                    };
                    if rank <= last {
                        return Err(XmlError::InvalidXml(
                            "XML declaration attributes are out of order".into(),
                        ));
                    }
                    last = rank;
                }

                let version = decl
                    .version()
                    .map_err(|e| XmlError::InvalidXml(e.to_string()))?;
                if version.as_ref() != "1.0" {
                    return Err(XmlError::UnsupportedXml(
                        "XML version other than 1.0".into(),
                    ));
                }
                if let Some(encoding) = decl.encoding() {
                    let encoding = encoding.map_err(|e| XmlError::InvalidXml(e.to_string()))?;
                    if !encoding.eq_ignore_ascii_case("UTF-8") {
                        return Err(XmlError::UnsupportedXml("input must declare UTF-8".into()));
                    }
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if depth != 0 {
        return Err(XmlError::InvalidXml("unclosed element".into()));
    }
    Ok(())
}

/// Refuses values that take the schema check too long: whole numbers above
/// `MAX_INTEGER_DIGITS`, and more than `MAX_WORDS` words in the values that state their type.
/// Base64 as long as such a number has letters.
pub(crate) fn check_values(document: &roxmltree::Document<'_>) -> Result<(), XmlError> {
    let mut words = 0;
    for node in document.descendants().filter(roxmltree::Node::is_element) {
        // Comments divide the content of an element into several texts.
        let content = || {
            let texts = node.children().filter(roxmltree::Node::is_text);
            texts.flat_map(|text| text.text().unwrap_or_default().bytes())
        };
        let is_space = |byte: u8| matches!(byte, b' ' | b'\t' | b'\r' | b'\n');
        let mut digits = 0;
        let is_number = content().all(|byte| {
            digits += usize::from(byte.is_ascii_digit());
            byte.is_ascii_digit() || matches!(byte, b'+' | b'-') || is_space(byte)
        });
        if is_number && digits > MAX_INTEGER_DIGITS {
            return Err(XmlError::Limit(LIMIT_INTEGER_DIGITS));
        }
        if node.has_attribute((super::constants::XSI_NS, "type")) {
            let mut after_space = true;
            for byte in content() {
                words += usize::from(after_space && !is_space(byte));
                after_space = is_space(byte);
            }
            if words > MAX_WORDS {
                return Err(XmlError::Limit(LIMIT_WORDS));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_limits_and_xml_whitespace() {
        assert_eq!(decode_base64(" Y Q==\t\r\n", 8).unwrap(), b"a");
        assert!(decode_base64("YQ==\u{a0}", 8).is_err());
        assert_eq!(decode_base64("YWFhYQ==", 4).unwrap(), b"aaaa");
        assert_eq!(
            decode_base64("YWFhYWE=", 4),
            Err("Decoded value exceeds the profile limit")
        );
        assert_eq!(
            decode_base64("YQ==     ", 4),
            Err("Encoded value exceeds the profile limit")
        );
    }

    #[test]
    fn declaration_policy_rejects_values_the_tree_parser_leaves_unchecked() {
        for decl in [
            "<?xml version='1.1'?>",
            "<?xml version='1.0' encoding='ISO-8859-1'?>",
            "<?xml version='1.0' standalone='maybe'?>",
            "<?xml version='1.0' unknown='yes'?>",
            "<?xml version='1.0' encoding='UTF-8' encoding='UTF-8'?>",
            "<?xml version='1.0' standalone='yes' encoding='UTF-8'?>",
        ] {
            assert!(document(&format!("{decl}<r/> ")).is_err(), "{decl}");
        }
        for decl in [
            "",
            "<?xml version='1.0'?>",
            "<?xml version='1.0' encoding='utf-8' standalone='yes'?>",
        ] {
            document(&format!("{decl}<r/> ")).unwrap();
        }
    }

    #[test]
    fn references_and_names_that_are_not_xml_are_refused() {
        for xml in [
            "<r>&#xD800;</r>",
            "<r>&#x110000;</r>",
            "<r a='&#xDFFF;'/>",
            "<r xmlns='urn:a' xmlns='urn:b'/>",
            "<r><?XmL a?></r>",
            "<?XML version='1.0'?><r/>",
        ] {
            assert!(
                matches!(document(xml), Err(XmlError::InvalidXml(_))),
                "{xml}"
            );
        }
        document("<r a='&#x10FFFF;'>&#xD7FF;<?xml-style a?></r>").unwrap();
    }

    #[test]
    fn many_namespace_declarations_are_accepted_and_do_not_hide_the_depth_limit() {
        let declarations = |count| -> String {
            (0..count)
                .map(|i| format!(" xmlns:p{i}='urn:{i}'"))
                .collect()
        };
        document(&format!("<r{}/>", declarations(250))).unwrap();
        assert!(matches!(
            document(&format!("<r{}/>", declarations(MAX_NAMESPACES + 1))),
            Err(XmlError::InvalidXml(_))
        ));
        let nested = |depth| {
            let open = format!("<r{}>", declarations(4));
            format!("{}{}", open.repeat(depth), "</r>".repeat(depth))
        };
        document(&nested(MAX_DEPTH)).unwrap();
        assert!(matches!(
            document(&nested(MAX_DEPTH + 1)),
            Err(XmlError::Limit(LIMIT_DEPTH))
        ));
    }

    fn limit(xml: &str) -> Option<&'static str> {
        match document(xml) {
            Ok(_) => None,
            Err(XmlError::Limit(limit)) => Some(limit),
            Err(error) => panic!("{error}"),
        }
    }

    #[test]
    fn attributes_are_limited_for_each_element_and_for_the_document() {
        let element = |count: usize| -> String {
            let attributes: String = (0..count).map(|i| format!(" a{i}=''")).collect();
            format!("<e{attributes}/>")
        };
        assert_eq!(limit(&element(MAX_ELEMENT_ATTRIBUTES)), None);
        let above = element(MAX_ELEMENT_ATTRIBUTES + 1);
        assert_eq!(limit(&above), Some(LIMIT_ELEMENT_ATTRIBUTES));

        let most = element(200).repeat(MAX_ATTRIBUTES / 200);
        assert_eq!(limit(&format!("<r>{most}</r>")), None);
        let above = format!("<r a=''>{most}</r>");
        assert_eq!(limit(&above), Some(LIMIT_ATTRIBUTES));
    }

    #[test]
    fn namespaces_are_counted_at_each_element() {
        let document = |namespaces: usize, content: &str| {
            let declarations: String = (0..namespaces)
                .map(|i| format!(" xmlns:p{i}='urn:{i}'"))
                .collect();
            format!("<r{declarations}>{content}</r>")
        };
        // The root counts its namespaces once for each declaration.
        let children = (MAX_NAMESPACE_COPIES - 250 * 250) / 250;
        assert_eq!(limit(&document(250, &"<e/>".repeat(children))), None);
        let above = document(250, &"<e/>".repeat(children + 1));
        assert_eq!(limit(&above), Some(LIMIT_NAMESPACES));
        // Each prefixed attribute is a search through the namespaces.
        let searches = "<e p0:a='' p0:b='' c=''/>".repeat(children / 2);
        assert_eq!(limit(&document(250, &searches)), None);
        let above = document(250, &(searches + "<e p0:a='' p0:b=''/>"));
        assert_eq!(limit(&above), Some(LIMIT_NAMESPACES));
        // A long name counts more than once, and only below its declaration.
        let long = format!("xmlns:p='{}'", "u".repeat(100_000));
        let wide = format!("<r {long}>{}</r>", "<e/>".repeat(2_000));
        assert_eq!(limit(&wide), Some(LIMIT_NAMESPACES));
        let beside = format!("<r><e {long}/>{}</r>", "<e/>".repeat(2_000));
        assert_eq!(limit(&beside), None);
        // Ten namespaces, as in an invoice, leave room for the most elements.
        let most = "<e/>".repeat(MAX_ELEMENTS - 1);
        assert_eq!(limit(&document(10, &most)), None);
    }

    #[test]
    fn the_same_attribute_with_two_prefixes_is_a_duplicate() {
        let xml = |second| format!("<r xmlns:p='u' xmlns:q='{second}' p:a='' b='' q:a=''/>");
        document(&xml("v")).unwrap();
        let error = document(&xml("u")).unwrap_err().to_string();
        assert!(error.contains("duplicate expanded attribute"), "{error}");
    }

    #[test]
    fn element_limit_accepts_scalar_text_and_trivia_at_the_boundary() {
        let mut input = "<r>".to_owned();
        input.push_str(&"<a>x</a>".repeat(99_999));
        input.push_str("<!--keep--><?keep yes?></r>");
        let doc = document(&input).unwrap();
        assert_eq!(
            doc.descendants()
                .filter(roxmltree::Node::is_element)
                .count(),
            100_000
        );
        input.insert_str(3, "<a/>");
        assert!(matches!(
            document(&input),
            Err(XmlError::Limit(LIMIT_ELEMENTS))
        ));
    }

    #[test]
    fn document_size_limit_accepts_exact_boundary_and_rejects_one_more_byte() {
        let limit = super::super::constants::MAX_XML_DOCUMENT_BYTES;
        let mut input = format!("<r>{}</r>", "x".repeat(limit - 7));
        assert_eq!(input.len(), limit);
        document(&input).unwrap();
        input.insert(3, 'x');
        assert!(matches!(
            document(&input),
            Err(XmlError::Limit(LIMIT_BYTES))
        ));
    }

    #[test]
    fn dom_budget_counts_text_and_trivia_separately_from_elements() {
        let input = "<r><a>x</a><!--keep--><?keep yes?></r>";
        let mut limits = XmlLimits {
            elements: 2,
            dom_nodes: 6,
            ..XmlLimits::default()
        };
        assert_eq!(
            document_with_limits(input, &limits)
                .unwrap()
                .descendants()
                .count(),
            6
        );
        limits.dom_nodes = 5;
        assert!(matches!(
            document_with_limits(input, &limits),
            Err(XmlError::Limit(LIMIT_NODES))
        ));
    }

    #[test]
    fn lexical_policy_bounds_input_and_rejects_dtds() {
        assert!(matches!(
            document("<!DOCTYPE r [<!ENTITY e 'x'>]><r>&e;</r>"),
            Err(XmlError::UnsupportedXml(_))
        ));
        for (input, limits, expected) in [
            (
                "<r/>",
                XmlLimits {
                    xml_bytes: 3,
                    elements: 10,
                    dom_nodes: 40,
                    depth: 2,
                },
                LIMIT_BYTES,
            ),
            (
                "<r><a/></r>",
                XmlLimits {
                    xml_bytes: 100,
                    elements: 1,
                    dom_nodes: 40,
                    depth: 2,
                },
                LIMIT_ELEMENTS,
            ),
            (
                "<r><a/></r>",
                XmlLimits {
                    xml_bytes: 100,
                    elements: 10,
                    dom_nodes: 40,
                    depth: 1,
                },
                LIMIT_DEPTH,
            ),
        ] {
            assert!(
                matches!(preflight(input, &limits), Err(XmlError::Limit(label)) if label == expected)
            );
        }
        document("<r><!-- <!DOCTYPE fake> --><![CDATA[<!DOCTYPE fake>]]></r>").unwrap();
    }
}
