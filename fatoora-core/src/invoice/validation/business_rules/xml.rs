//! Immutable view of the original XML, without an invoice model round trip.
use super::{FailureKind, Limits};
use crate::invoice::xml::lexical::{self, XmlError, XmlLimits};
use roxmltree::Node;
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
};

pub(super) const UBL: &str = "urn:oasis:names:specification:ubl:schema:xsd:Invoice-2";
pub(super) const CREDIT_NOTE: &str = "urn:oasis:names:specification:ubl:schema:xsd:CreditNote-2";
pub(super) const CAC: &str =
    "urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2";
pub(super) const CBC: &str = "urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2";
pub(super) type NodeId = usize;
pub(super) type Name = (&'static str, &'static str);
pub(super) const fn a(name: &'static str) -> Name {
    (CAC, name)
}
pub(super) const fn b(name: &'static str) -> Name {
    (CBC, name)
}

#[derive(Debug)]
pub(super) struct Element {
    pub namespace: String,
    pub name: String,
    pub text: String,
    /// XDM child::text() values, excluding descendant element text.
    pub direct_text: Vec<String>,
    pub parent: Option<NodeId>,
    pub children: Vec<NodeId>,
    pub location: String,
    /// The namespace and value of the attributes with each local name.
    attributes: HashMap<String, Vec<(String, String)>>,
}

/// Reading this much text counts as one step.
const STEP_BYTES: usize = 8;
/// Any lookup takes as long as this many steps.
const LOOKUP_STEPS: usize = 4;

#[derive(Debug)]
pub(super) struct XmlView {
    nodes: Vec<Element>,
    /// The elements with each local name, in document order. A rule looks names up for
    /// every context, so scanning the document each time would be quadratic.
    by_name: HashMap<String, Vec<NodeId>>,
    /// Answers about the whole document, by the question.
    answers: RefCell<HashMap<&'static str, bool>>,
    /// How many elements the rules have looked at, see `is_exhausted`.
    steps: Cell<usize>,
    max_steps: usize,
}

impl XmlView {
    pub fn parse(input: &str, limits: &Limits) -> Result<Self, FailureKind> {
        let input = lexical::with_line_feeds(input, &limits.xml())?;
        let document = lexical::document_with_limits(&input, &limits.xml())?;
        lexical::check_values(&document)?;
        let root = document.root_element();
        let mut view = Self {
            nodes: Vec::new(),
            by_name: HashMap::new(),
            answers: RefCell::default(),
            steps: Cell::new(0),
            max_steps: limits.steps,
        };
        view.copy_element(root, None, "", 1, &mut 0, limits)?;
        Ok(view)
    }

    fn copy_element(
        &mut self,
        node: Node<'_, '_>,
        parent: Option<NodeId>,
        prefix: &str,
        ordinal: usize,
        retained: &mut usize,
        limits: &Limits,
    ) -> Result<NodeId, FailureKind> {
        let name = node.tag_name().name().to_owned();
        let namespace = node.tag_name().namespace().unwrap_or_default().to_owned();
        let location = format!(
            "{prefix}/*[local-name()={} and namespace-uri()={}][{ordinal}]",
            xpath_literal(&name),
            xpath_literal(&namespace)
        );
        let text = crate::invoice::xml::nav::content(node);
        // XML CDATA boundaries do not create XDM text-node boundaries. Other
        // child node kinds do, and zero-length text nodes are omitted.
        let mut direct_text = Vec::new();
        let mut text_run = String::new();
        for child in node.children() {
            if child.is_text() {
                text_run.push_str(child.text().unwrap_or_default());
            } else if !text_run.is_empty() {
                direct_text.push(std::mem::take(&mut text_run));
            }
        }
        if !text_run.is_empty() {
            direct_text.push(text_run);
        }
        let mut attributes: HashMap<_, Vec<_>> = HashMap::new();
        for attr in node.attributes() {
            let namespace = attr.namespace().unwrap_or_default().to_owned();
            let named = attributes.entry(attr.name().to_owned()).or_default();
            named.push((namespace, attr.value().to_owned()));
        }
        let size = name.len()
            + namespace.len()
            + location.len()
            + text.len()
            + direct_text.iter().map(String::len).sum::<usize>()
            + node
                .attributes()
                .map(|attr| {
                    attr.namespace().map_or(0, str::len) + attr.name().len() + attr.value().len()
                })
                .sum::<usize>();
        *retained = retained
            .checked_add(size)
            .ok_or(FailureKind::Limit("XML retained bytes"))?;
        if *retained > limits.retained_bytes {
            return Err(FailureKind::Limit("XML retained bytes"));
        }
        let id = self.nodes.len();
        match self.by_name.get_mut(&name) {
            Some(named) => named.push(id),
            None => {
                self.by_name.insert(name.clone(), vec![id]);
            }
        }
        self.nodes.push(Element {
            namespace,
            name,
            text,
            direct_text,
            parent,
            children: Vec::new(),
            location: location.clone(),
            attributes,
        });
        let mut counts = HashMap::new();
        for child in node.children().filter(Node::is_element) {
            let key = (child.tag_name().namespace(), child.tag_name().name());
            let ordinal = counts.entry(key).or_insert(0);
            *ordinal += 1;
            let child =
                self.copy_element(child, Some(id), &location, *ordinal, retained, limits)?;
            self.nodes[id].children.push(child);
        }
        Ok(id)
    }

    /// Many rules look at other elements for each of their contexts. When the steps are used up, no element is found any more, so
    /// that the rule ends soon, and its result means nothing.
    fn is_exhausted(&self) -> bool {
        self.steps.get() > self.max_steps
    }
    /// The result of a rule, if there were enough steps for it.
    pub fn within_steps<T>(&self, result: Result<T, FailureKind>) -> Result<T, FailureKind> {
        if self.is_exhausted() {
            return Err(FailureKind::Limit("rule steps"));
        }
        result
    }
    fn count_steps(&self, steps: usize) {
        self.steps.set(self.steps.get().saturating_add(steps));
    }

    pub fn node(&self, id: NodeId) -> &Element {
        let node = &self.nodes[id];
        // The caller may read the whole text.
        self.count_steps(1 + node.text.len() / STEP_BYTES);
        node
    }
    /// The answer to a question about the whole document, which is found once.
    pub fn once(&self, question: &'static str, answer: impl FnOnce() -> bool) -> bool {
        if let Some(&known) = self.answers.borrow().get(question) {
            return known;
        }
        let answer = answer();
        self.answers.borrow_mut().insert(question, answer);
        answer
    }
    pub fn parent(&self, id: NodeId) -> Option<NodeId> {
        self.nodes[id].parent
    }
    pub fn location(&self, id: NodeId) -> &str {
        &self.nodes[id].location
    }
    pub fn elements(&self) -> impl Iterator<Item = (NodeId, &Element)> {
        self.count_steps(self.nodes.len());
        let found = if self.is_exhausted() {
            &[][..]
        } else {
            &self.nodes
        };
        found.iter().enumerate()
    }
    pub fn all(&self, namespace: &str, name: &str) -> Vec<NodeId> {
        let named = self.by_name.get(name).map_or(&[][..], Vec::as_slice);
        self.count_steps(LOOKUP_STEPS + named.len());
        if self.is_exhausted() {
            return Vec::new();
        }
        named
            .iter()
            .copied()
            .filter(|&id| self.is(id, namespace, name))
            .collect()
    }
    pub fn is(&self, id: NodeId, namespace: &str, name: &str) -> bool {
        self.nodes[id].namespace == namespace && self.nodes[id].name == name
    }
    pub fn is_document_root(&self, id: NodeId) -> bool {
        id == 0 && (self.is(id, UBL, "Invoice") || self.is(id, CREDIT_NOTE, "CreditNote"))
    }
    pub fn children(&self, id: NodeId, namespace: &str, name: &str) -> Vec<NodeId> {
        let children = &self.nodes[id].children;
        self.count_steps(LOOKUP_STEPS + children.len());
        if self.is_exhausted() {
            return Vec::new();
        }
        children
            .iter()
            .copied()
            .filter(|&id| self.is(id, namespace, name))
            .collect()
    }
    pub fn path(&self, id: NodeId, steps: &[Name]) -> Vec<NodeId> {
        let mut nodes = vec![id];
        for &(namespace, name) in steps {
            nodes = nodes
                .into_iter()
                .flat_map(|id| self.children(id, namespace, name))
                .collect();
        }
        nodes
    }
    pub fn all_path(&self, steps: &[Name]) -> Vec<NodeId> {
        let Some((&(namespace, name), rest)) = steps.split_first() else {
            return Vec::new();
        };
        let mut nodes: Vec<_> = self
            .all(namespace, name)
            .into_iter()
            .flat_map(|id| self.path(id, rest))
            .collect();
        nodes.sort_unstable();
        nodes.dedup();
        nodes
    }
    pub fn attribute(&self, id: NodeId, namespace: &str, name: &str) -> Option<&str> {
        self.count_steps(LOOKUP_STEPS);
        let named = self.nodes[id].attributes.get(name)?;
        let (_, value) = named.iter().find(|(found, _)| found == namespace)?;
        self.count_steps(value.len() / STEP_BYTES);
        Some(value)
    }
    pub fn singleton_text(&self, nodes: &[NodeId]) -> Result<Option<&str>, FailureKind> {
        match nodes {
            [] => Ok(None),
            [id] => Ok(Some(&self.node(*id).text)),
            _ => Err(FailureKind::Cardinality),
        }
    }
}

impl Limits {
    fn xml(&self) -> XmlLimits {
        XmlLimits {
            xml_bytes: self.xml_bytes,
            elements: self.elements,
            dom_nodes: self.dom_nodes,
            depth: self.depth,
        }
    }
}

impl From<XmlError> for FailureKind {
    fn from(error: XmlError) -> Self {
        match error {
            XmlError::InvalidXml(message) => Self::InvalidXml(message),
            XmlError::UnsupportedXml(message) => Self::UnsupportedXml(message),
            XmlError::Limit(limit) => Self::Limit(limit),
        }
    }
}

pub(super) fn is_xml_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\r' | '\n')
}
pub(super) fn normalize_space(value: &str) -> String {
    value
        .split(is_xml_space)
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn xpath_literal(value: &str) -> String {
    if !value.contains('\'') {
        format!("'{value}'")
    } else if !value.contains('"') {
        format!("\"{value}\"")
    } else {
        format!(
            "concat({})",
            value
                .split('\'')
                .map(|part| format!("'{part}'"))
                .collect::<Vec<_>>()
                .join(",\"'\",")
        )
    }
}
