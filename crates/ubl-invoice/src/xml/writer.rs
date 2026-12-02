//! A small XML writer that produces indented UBL.

use std::fmt::Write as _;

use quick_xml::escape::escape;

use super::{Tag, XmlElement};

const INDENT: &str = "  ";

/// Builds an XML document in memory.
///
/// Writing to a `String` cannot fail, so none of the methods return a
/// `Result`. That keeps the generated `write` implementations free of error
/// plumbing.
// `pub` inside a private module: the type appears in the sealed half of the
// `Document` trait, yet stays unnameable outside this crate.
#[derive(Debug, Default)]
pub struct XmlWriter {
    out: String,
    depth: usize,
}

impl XmlWriter {
    /// Starts a document with the XML declaration.
    pub(crate) fn new() -> Self {
        Self {
            out: String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n"),
            depth: 0,
        }
    }

    /// Returns the document written so far.
    pub(crate) fn finish(self) -> String {
        self.out
    }

    /// Writes an element that holds text, skipping attributes without a value.
    pub(crate) fn leaf(&mut self, tag: Tag, attributes: &[(&str, Option<&str>)], text: &str) {
        self.start_tag(tag, attributes);
        self.out.push('>');
        self.out.push_str(&escape(text));
        self.end_tag(tag);
    }

    /// Writes an element whose children are produced by `children`.
    ///
    /// An element that ends up without children is written self-closing, so an
    /// aggregate with only empty optional fields does not leave an open and a
    /// close tag with nothing but whitespace between them.
    pub(crate) fn nested(
        &mut self,
        tag: Tag,
        attributes: &[(&str, Option<&str>)],
        children: impl FnOnce(&mut Self),
    ) {
        self.start_tag(tag, attributes);
        let before_children = self.out.len();
        self.out.push_str(">\n");
        let after_open = self.out.len();

        self.depth += 1;
        children(self);
        self.depth -= 1;

        if self.out.len() == after_open {
            self.out.truncate(before_children);
            self.out.push_str("/>\n");
        } else {
            self.indent();
            self.end_tag(tag);
        }
    }

    /// Writes the root element with its namespace declarations.
    pub(crate) fn root(
        &mut self,
        local: &str,
        namespaces: &[(&str, &str)],
        children: impl FnOnce(&mut Self),
    ) {
        let _ = write!(self.out, "<{local}");
        for (prefix, uri) in namespaces {
            let separator = if prefix.is_empty() { "" } else { ":" };
            let _ = write!(self.out, " xmlns{separator}{prefix}=\"{}\"", escape(*uri));
        }
        self.out.push_str(">\n");

        self.depth += 1;
        children(self);
        self.depth -= 1;

        let _ = writeln!(self.out, "</{local}>");
    }

    /// Writes an XML fragment as is, for content this crate does not model.
    pub(crate) fn raw(&mut self, xml: &str) {
        let xml = xml.trim();
        if xml.is_empty() {
            return;
        }
        self.indent();
        self.out.push_str(xml);
        self.out.push('\n');
    }

    /// Writes a mandatory element.
    pub(crate) fn one<T: XmlElement>(&mut self, tag: Tag, value: &T) {
        value.write(tag, self);
    }

    /// Writes an optional element when it has a value.
    pub(crate) fn opt<T: XmlElement>(&mut self, tag: Tag, value: Option<&T>) {
        if let Some(value) = value {
            value.write(tag, self);
        }
    }

    /// Writes a repeatable element once per value.
    pub(crate) fn many<T: XmlElement>(&mut self, tag: Tag, values: &[T]) {
        for value in values {
            value.write(tag, self);
        }
    }

    fn start_tag(&mut self, tag: Tag, attributes: &[(&str, Option<&str>)]) {
        self.indent();
        let _ = write!(self.out, "<{}{}", tag.ns.prefix(), tag.local);
        for (name, value) in attributes {
            if let Some(value) = value {
                let _ = write!(self.out, " {name}=\"{}\"", escape(*value));
            }
        }
    }

    fn end_tag(&mut self, tag: Tag) {
        let _ = writeln!(self.out, "</{}{}>", tag.ns.prefix(), tag.local);
    }

    fn indent(&mut self) {
        for _ in 0..self.depth {
            self.out.push_str(INDENT);
        }
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;
    use crate::xml::{cac, cbc};

    #[test]
    fn leaf_escapes_text_and_attribute_values() {
        let mut writer = XmlWriter::default();

        writer.leaf(
            cbc("Name"),
            &[("languageID", Some("a\"b"))],
            "Fish & Chips <Ltd>",
        );

        assert_eq!(
            writer.finish(),
            "<cbc:Name languageID=\"a&quot;b\">Fish &amp; Chips &lt;Ltd&gt;</cbc:Name>\n"
        );
    }

    #[test]
    fn leaf_skips_attributes_without_value() {
        let mut writer = XmlWriter::default();

        writer.leaf(cbc("ID"), &[("schemeID", None)], "1");

        assert_eq!(writer.finish(), "<cbc:ID>1</cbc:ID>\n");
    }

    #[test]
    fn nested_indents_children() {
        let mut writer = XmlWriter::default();

        writer.nested(cac("Country"), &[], |writer| {
            writer.leaf(cbc("IdentificationCode"), &[], "BE");
        });

        assert_eq!(
            writer.finish(),
            "<cac:Country>\n  <cbc:IdentificationCode>BE</cbc:IdentificationCode>\n</cac:Country>\n"
        );
    }

    #[test]
    fn nested_without_children_is_self_closing() {
        let mut writer = XmlWriter::default();

        writer.nested(cac("Country"), &[], |_| {});

        assert_eq!(writer.finish(), "<cac:Country/>\n");
    }
}
