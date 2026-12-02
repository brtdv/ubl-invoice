//! Turning whole documents into XML and back.

use crate::Error;
use crate::xml::{CAC_NAMESPACE, CBC_NAMESPACE, EXT_NAMESPACE, Element, XmlWriter, parse};

/// A UBL document type, such as an invoice or a credit note.
///
/// The trait is implemented by the generated document structs in
/// [`documents`](crate::documents). It cannot be implemented outside this
/// crate, because reading and writing rely on internals of the XML layer.
///
/// ```
/// use ubl_invoice::Document;
/// use ubl_invoice::documents::Invoice;
///
/// assert_eq!(Invoice::ROOT_ELEMENT, "Invoice");
/// ```
pub trait Document: private::DocumentXml {
    /// Local name of the root element, such as `Invoice`.
    const ROOT_ELEMENT: &'static str;

    /// Namespace URI of the root element.
    const NAMESPACE: &'static str;

    /// Writes the document as indented XML.
    fn to_xml(&self) -> String {
        self.to_xml_with(&WriteOptions::default())
    }

    /// Writes the document as indented XML, with extra settings.
    fn to_xml_with(&self, options: &WriteOptions) -> String {
        let mut namespaces = vec![
            ("", Self::NAMESPACE),
            ("cac", CAC_NAMESPACE),
            ("cbc", CBC_NAMESPACE),
        ];
        // Declared only when used, so that documents without extensions keep
        // the three namespaces receivers expect.
        if self.has_extensions() {
            namespaces.push(("ext", EXT_NAMESPACE));
        }
        namespaces.extend(
            options
                .namespaces
                .iter()
                .map(|(prefix, uri)| (prefix.as_str(), uri.as_str())),
        );

        let mut writer = XmlWriter::new();
        writer.root(Self::ROOT_ELEMENT, &namespaces, |writer| {
            self.write_children(writer);
        });
        writer.finish()
    }

    /// Reads a document from XML.
    ///
    /// Elements are matched by name, so their order in the input does not
    /// matter, and elements this document type does not know are skipped.
    /// Use the validator to check whether a document follows the schema.
    ///
    /// # Errors
    ///
    /// - [`Error::Xml`] when the input is not well-formed XML.
    /// - [`Error::UnexpectedRoot`] when the root element belongs to another
    ///   document type.
    /// - [`Error::MissingElement`] or [`Error::MissingAttribute`] when the
    ///   input lacks something the schema marks as mandatory.
    /// - [`Error::InvalidValue`] when a date, number or boolean does not parse.
    fn from_xml(xml: &str) -> Result<Self, Error> {
        let root = parse(xml)?;
        let is_expected_root =
            root.local() == Self::ROOT_ELEMENT && root.namespace_uri() == Some(Self::NAMESPACE);
        if !is_expected_root {
            return Err(Error::UnexpectedRoot {
                expected: Self::ROOT_ELEMENT,
                found: root.local().to_owned(),
            });
        }
        Self::read_children(&root)
    }
}

/// Settings for [`Document::to_xml_with`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WriteOptions {
    namespaces: Vec<(String, String)>,
}

impl WriteOptions {
    /// Declares an extra namespace on the root element.
    ///
    /// Needed when the raw content of a
    /// [`UblExtension`](crate::ext::UblExtension) uses a prefix that it does
    /// not declare itself.
    ///
    /// ```
    /// use ubl_invoice::WriteOptions;
    ///
    /// let options = WriteOptions::default().namespace("sig", "urn:example:signature");
    /// ```
    #[must_use]
    pub fn namespace(mut self, prefix: impl Into<String>, uri: impl Into<String>) -> Self {
        self.namespaces.push((prefix.into(), uri.into()));
        self
    }
}

pub(crate) mod private {
    //! The crate-internal half of [`Document`](super::Document), which also
    //! seals the trait.

    use super::{Element, Error, XmlWriter};

    pub trait DocumentXml: Sized {
        /// Writes everything inside the root element.
        fn write_children(&self, writer: &mut XmlWriter);

        /// Reads the document from its root element.
        fn read_children(root: &Element<'_>) -> Result<Self, Error>;

        /// Tells whether the `ext` namespace has to be declared.
        fn has_extensions(&self) -> bool;
    }
}
