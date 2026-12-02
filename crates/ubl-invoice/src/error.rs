//! The error type shared by reading and validating UBL documents.

/// Everything that can go wrong while reading a UBL document.
///
/// Writing a document cannot fail: the model only holds values that have a
/// valid XML representation, and required elements are required fields.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The input is not well-formed XML.
    #[error("malformed XML: {0}")]
    Xml(#[source] Box<dyn std::error::Error + Send + Sync>),

    /// The input holds no root element at all.
    #[error("the document has no root element")]
    EmptyDocument,

    /// The root element is not the one the requested document type expects.
    #[error("expected root element `{expected}`, found `{found}`")]
    UnexpectedRoot {
        /// Local name of the root element the document type declares.
        expected: &'static str,
        /// Local name of the root element in the input.
        found: String,
    },

    /// An element that the UBL schema marks as mandatory is absent.
    #[error("`{parent}` misses the required element `{element}`")]
    MissingElement {
        /// Local name of the element that should contain `element`.
        parent: String,
        /// Qualified name, such as `cbc:ID`, of the absent element.
        element: String,
    },

    /// An attribute that the UBL schema marks as mandatory is absent.
    #[error("`{element}` misses the required attribute `{attribute}`")]
    MissingAttribute {
        /// Local name of the element that should carry the attribute.
        element: String,
        /// Name of the absent attribute.
        attribute: &'static str,
    },

    /// Embedded binary content is not valid Base64.
    #[error("the embedded content `{filename}` is not valid Base64")]
    InvalidBase64 {
        /// File name of the content, or a placeholder when it has none.
        filename: String,
    },

    /// The text of an element does not parse as the type the schema declares.
    #[error("`{element}` holds `{value}`, which is not a valid {expected}")]
    InvalidValue {
        /// Local name of the offending element.
        element: String,
        /// The text as found in the document.
        value: String,
        /// Human readable name of the expected type, such as `decimal`.
        expected: &'static str,
    },
}

impl Error {
    /// Wraps a parser error without exposing the XML library in the public API,
    /// so that upgrading that library is not a breaking change.
    pub(crate) fn xml(source: impl std::error::Error + Send + Sync + 'static) -> Self {
        Self::Xml(Box::new(source))
    }
}
