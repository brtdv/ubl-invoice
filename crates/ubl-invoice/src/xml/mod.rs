//! The XML layer underneath the UBL model.
//!
//! Every type of the model implements [`XmlElement`]. Writing goes through
//! [`XmlWriter`], reading goes through an [`Element`] tree that [`parse`]
//! builds from the input. Both sides address elements with a [`Tag`], so an
//! element name is spelled once and used for writing and reading alike.

mod reader;
mod writer;

pub(crate) use reader::{Element, parse};
pub(crate) use writer::XmlWriter;

use crate::Error;

/// Namespace URI of the common basic components (`cbc`).
pub const CBC_NAMESPACE: &str =
    "urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2";
/// Namespace URI of the common aggregate components (`cac`).
pub const CAC_NAMESPACE: &str =
    "urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2";
/// Namespace URI of the common extension components (`ext`).
pub const EXT_NAMESPACE: &str =
    "urn:oasis:names:specification:ubl:schema:xsd:CommonExtensionComponents-2";

/// The namespaces an element inside a UBL document can live in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ns {
    /// Common basic components: the leaf elements that hold a value.
    Cbc,
    /// Common aggregate components: elements that group other elements.
    Cac,
    /// Common extension components.
    Ext,
    /// Any other namespace, including the one of the document root.
    Other,
}

impl Ns {
    /// The prefix this crate writes for the namespace.
    pub(crate) const fn prefix(self) -> &'static str {
        match self {
            Self::Cbc => "cbc:",
            Self::Cac => "cac:",
            Self::Ext => "ext:",
            Self::Other => "",
        }
    }

    /// Maps a namespace URI found in a document onto a known namespace.
    pub(crate) fn from_uri(uri: &str) -> Self {
        match uri {
            CBC_NAMESPACE => Self::Cbc,
            CAC_NAMESPACE => Self::Cac,
            EXT_NAMESPACE => Self::Ext,
            _ => Self::Other,
        }
    }
}

/// The name of a UBL element: a known namespace plus a local name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Tag {
    pub(crate) ns: Ns,
    pub(crate) local: &'static str,
}

impl Tag {
    /// The name as written in a document, such as `cbc:ID`.
    pub(crate) fn qualified(self) -> String {
        format!("{}{}", self.ns.prefix(), self.local)
    }
}

/// Names an element of the common basic components.
pub(crate) const fn cbc(local: &'static str) -> Tag {
    Tag { ns: Ns::Cbc, local }
}

/// Names an element of the common aggregate components.
pub(crate) const fn cac(local: &'static str) -> Tag {
    Tag { ns: Ns::Cac, local }
}

/// Names an element of the common extension components.
pub(crate) const fn ext(local: &'static str) -> Tag {
    Tag { ns: Ns::Ext, local }
}

/// A value that maps onto exactly one XML element.
///
/// The element name is passed in rather than owned by the type, because UBL
/// reuses one type under many element names: an `AddressType` appears as
/// `cac:PostalAddress`, `cac:DeliveryAddress` and so on.
pub(crate) trait XmlElement: Sized {
    /// Writes the value as an element named `tag`.
    fn write(&self, tag: Tag, writer: &mut XmlWriter);

    /// Reads the value from an element that was already matched by name.
    fn read(element: &Element<'_>) -> Result<Self, Error>;
}

// Aggregates sit behind a `Box` in the model to keep the structs small and to
// break the cycles in the UBL schema (a `Party` can hold an agent `Party`).
impl<T: XmlElement> XmlElement for Box<T> {
    fn write(&self, tag: Tag, writer: &mut XmlWriter) {
        (**self).write(tag, writer);
    }

    fn read(element: &Element<'_>) -> Result<Self, Error> {
        T::read(element).map(Box::new)
    }
}
