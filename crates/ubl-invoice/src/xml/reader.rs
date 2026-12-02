//! Parses XML into an [`Element`] tree that the model reads from.

use quick_xml::XmlVersion;
use quick_xml::escape::resolve_predefined_entity;
use quick_xml::events::{BytesRef, BytesStart, Event};
use quick_xml::name::ResolveResult;
use quick_xml::reader::NsReader;

use super::{Ns, Tag, XmlElement};
use crate::Error;

/// One XML element with its attributes, text and child elements.
///
/// A tree is used instead of streaming because UBL readers in the wild are
/// lenient about element order, and looking elements up by name keeps this
/// crate just as tolerant. Invoices are small, so the tree costs little.
///
/// The type is `pub` inside a private module: it appears in the sealed half of
/// the `Document` trait, yet stays unnameable outside this crate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element<'a> {
    ns: Ns,
    /// The namespace URI, kept only when it is not one of the known ones.
    namespace_uri: Option<Box<str>>,
    local: Box<str>,
    attributes: Vec<(Box<str>, Box<str>)>,
    text: String,
    children: Vec<Element<'a>>,
    /// The unparsed source between the start and end tag.
    inner_xml: &'a str,
}

impl<'a> Element<'a> {
    /// The local name, without prefix.
    pub(crate) fn local(&self) -> &str {
        &self.local
    }

    /// The namespace URI of an element outside the `cbc`, `cac` and `ext` namespaces.
    pub(crate) fn namespace_uri(&self) -> Option<&str> {
        self.namespace_uri.as_deref()
    }

    /// Tells whether the element carries the given name.
    pub(crate) fn is(&self, tag: Tag) -> bool {
        self.ns == tag.ns && *self.local == *tag.local
    }

    /// The text directly inside the element, with entities resolved.
    pub(crate) fn text(&self) -> &str {
        &self.text
    }

    /// The text without surrounding whitespace, as most UBL types define it.
    pub(crate) fn trimmed(&self) -> &str {
        self.text.trim()
    }

    /// The unparsed XML between the start and end tag.
    pub(crate) fn inner_xml(&self) -> &'a str {
        self.inner_xml
    }

    /// All attributes in document order, excluding namespace declarations.
    pub(crate) fn attributes(&self) -> impl Iterator<Item = (&str, &str)> {
        self.attributes
            .iter()
            .map(|(name, value)| (&**name, &**value))
    }

    /// The value of an attribute.
    pub(crate) fn attr(&self, name: &str) -> Option<&str> {
        self.attributes()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| value)
    }

    /// The value of an optional attribute, as an owned string for the model.
    pub(crate) fn attr_owned(&self, name: &str) -> Option<String> {
        self.attr(name).map(str::to_owned)
    }

    /// The value of an attribute the schema marks as required.
    pub(crate) fn required_attr(&self, name: &'static str) -> Result<String, Error> {
        self.attr_owned(name)
            .ok_or_else(|| Error::MissingAttribute {
                element: self.local.to_string(),
                attribute: name,
            })
    }

    /// The child elements with the given name.
    pub(crate) fn all(&self, tag: Tag) -> impl Iterator<Item = &Element<'a>> {
        self.children.iter().filter(move |child| child.is(tag))
    }

    /// The first child element with the given name.
    pub(crate) fn first(&self, tag: Tag) -> Option<&Element<'a>> {
        self.all(tag).next()
    }

    /// Reads a mandatory child element.
    pub(crate) fn one<T: XmlElement>(&self, tag: Tag) -> Result<T, Error> {
        let child = self.first(tag).ok_or_else(|| Error::MissingElement {
            parent: self.local.to_string(),
            element: tag.qualified(),
        })?;
        T::read(child)
    }

    /// Reads an optional child element.
    pub(crate) fn opt<T: XmlElement>(&self, tag: Tag) -> Result<Option<T>, Error> {
        self.first(tag).map(T::read).transpose()
    }

    /// Reads a repeatable child element.
    pub(crate) fn many<T: XmlElement>(&self, tag: Tag) -> Result<Vec<T>, Error> {
        self.all(tag).map(T::read).collect()
    }

    /// Builds the error for text that does not parse as `expected`.
    pub(crate) fn invalid_value(&self, expected: &'static str) -> Error {
        Error::InvalidValue {
            element: self.local.to_string(),
            value: self.trimmed().to_owned(),
            expected,
        }
    }

    fn open(
        ns: Ns,
        namespace_uri: Option<Box<str>>,
        start: &BytesStart<'_>,
    ) -> Result<Self, Error> {
        let mut attributes = Vec::new();
        for attribute in start.attributes() {
            let attribute = attribute.map_err(Error::xml)?;
            let name = attribute.key.as_ref();
            // Namespace declarations are resolved by the parser and carry no
            // business data, so they stay out of the attribute list.
            if name == "xmlns" || name.starts_with("xmlns:") {
                continue;
            }
            let value = attribute
                .normalized_value(XmlVersion::Implicit1_0)
                .map_err(Error::xml)?;
            attributes.push((name.into(), value.as_ref().into()));
        }

        Ok(Self {
            ns,
            namespace_uri,
            local: start.local_name().as_ref().into(),
            attributes,
            text: String::new(),
            children: Vec::new(),
            inner_xml: "",
        })
    }
}

/// Parses a document and returns its root element.
///
/// # Errors
///
/// Returns [`Error::Xml`] when the input is not well-formed and
/// [`Error::EmptyDocument`] when it holds no element.
pub(crate) fn parse(xml: &str) -> Result<Element<'_>, Error> {
    let mut reader = NsReader::from_str(xml);
    // Each open element is kept with the offset where its content starts, so
    // the raw content can be sliced out once the end tag is reached.
    let mut open: Vec<(Element<'_>, usize)> = Vec::new();
    let mut root = None;

    loop {
        let event_start = position(&reader);
        let (resolved, event) = reader.read_resolved_event().map_err(Error::xml)?;
        let (ns, namespace_uri) = namespace_of(&resolved);
        let event_end = position(&reader);

        match event {
            Event::Start(start) => {
                open.push((Element::open(ns, namespace_uri, &start)?, event_end));
            }
            Event::Empty(start) => {
                let element = Element::open(ns, namespace_uri, &start)?;
                attach(&mut open, &mut root, element);
            }
            Event::End(_) => {
                // The parser rejects unbalanced end tags before this point.
                if let Some((mut element, content_start)) = open.pop() {
                    element.inner_xml = &xml[content_start..event_start];
                    attach(&mut open, &mut root, element);
                }
            }
            Event::Text(text) => push_text(&mut open, &text.xml10_content()),
            Event::CData(data) => push_text(&mut open, &data.xml10_content()),
            Event::GeneralRef(reference) => push_text(&mut open, &resolve_reference(&reference)?),
            Event::Eof => break,
            _ => {}
        }
    }

    root.ok_or(Error::EmptyDocument)
}

fn position(reader: &NsReader<&[u8]>) -> usize {
    // The input is a `&str`, so every offset the parser reports fits a `usize`.
    usize::try_from(reader.buffer_position()).unwrap_or(usize::MAX)
}

fn namespace_of(resolved: &ResolveResult<'_>) -> (Ns, Option<Box<str>>) {
    let ResolveResult::Bound(namespace) = resolved else {
        return (Ns::Other, None);
    };
    match Ns::from_uri(namespace.0) {
        Ns::Other => (Ns::Other, Some(namespace.0.into())),
        known => (known, None),
    }
}

fn attach<'a>(
    open: &mut [(Element<'a>, usize)],
    root: &mut Option<Element<'a>>,
    element: Element<'a>,
) {
    match open.last_mut() {
        Some((parent, _)) => parent.children.push(element),
        // A second root element is not well-formed; the first one wins.
        None => {
            root.get_or_insert(element);
        }
    }
}

fn push_text(open: &mut [(Element<'_>, usize)], text: &str) {
    if let Some((element, _)) = open.last_mut() {
        element.text.push_str(text);
    }
}

fn resolve_reference(reference: &BytesRef<'_>) -> Result<String, Error> {
    if let Some(character) = reference.resolve_char_ref().map_err(Error::xml)? {
        return Ok(character.to_string());
    }
    // UBL documents carry no DTD, so only the five predefined entities exist.
    resolve_predefined_entity(reference)
        .map(str::to_owned)
        .ok_or_else(|| Error::Xml(format!("unknown entity `&{};`", &**reference).into()))
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;
    use crate::xml::{cac, cbc};

    const PARTY: &str = r#"<cac:Party xmlns:cac="urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2" xmlns:cbc="urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2">
        <cbc:EndpointID schemeID="0208">0123456789</cbc:EndpointID>
        <cac:PartyName><cbc:Name>Fish &amp; Chips &#66;V<![CDATA[ <1>]]></cbc:Name></cac:PartyName>
    </cac:Party>"#;

    #[test]
    fn parse_resolves_namespaces_regardless_of_prefix() {
        let xml = r#"<x:Party xmlns:x="urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2"/>"#;

        let root = parse(xml).unwrap();

        assert!(root.is(cac("Party")), "unexpected root: {root:?}");
    }

    #[test]
    fn parse_reads_attributes() {
        let root = parse(PARTY).unwrap();

        let endpoint = root.first(cbc("EndpointID")).unwrap();

        assert_eq!(endpoint.attr("schemeID"), Some("0208"));
    }

    #[test]
    fn parse_joins_text_entities_and_cdata() {
        let root = parse(PARTY).unwrap();

        let name = root
            .first(cac("PartyName"))
            .unwrap()
            .first(cbc("Name"))
            .unwrap();

        assert_eq!(name.text(), "Fish & Chips BV <1>");
    }

    #[test]
    fn parse_keeps_the_raw_content_of_an_element() {
        let root = parse(PARTY).unwrap();

        let party_name = root.first(cac("PartyName")).unwrap();

        assert_eq!(
            party_name.inner_xml(),
            "<cbc:Name>Fish &amp; Chips &#66;V<![CDATA[ <1>]]></cbc:Name>"
        );
    }

    #[test]
    fn parse_returns_error_when_input_has_no_element() {
        let error = parse("<?xml version=\"1.0\"?>").unwrap_err();

        assert_eq!(error.to_string(), "the document has no root element");
    }

    #[test]
    fn parse_returns_error_when_tags_are_unbalanced() {
        let error = parse("<a><b></a>").unwrap_err();

        assert!(matches!(error, Error::Xml(_)), "unexpected error: {error}");
    }

    #[test]
    fn one_returns_error_when_element_is_missing() {
        let root = parse(PARTY).unwrap();

        let error = root.one::<bool>(cbc("CopyIndicator")).unwrap_err();

        assert_eq!(
            error.to_string(),
            "`Party` misses the required element `cbc:CopyIndicator`"
        );
    }
}
