//! Embedded binary content, such as a PDF attached to an invoice.

use super::base64;
use crate::Error;
use crate::xml::{Element, Tag, XmlElement, XmlWriter};

/// Binary content embedded in a document (`BinaryObjectType`).
///
/// The content is kept in its Base64 form, exactly as it travels in the XML.
/// An attachment can be megabytes large, and most callers either pass it on
/// untouched or decode it once into a file, so decoding eagerly would only
/// cost memory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BinaryObject {
    /// The content, Base64 encoded.
    pub value: String,
    /// Media type of the content, such as `application/pdf` (`mimeCode`).
    pub mime_code: String,
    /// File name of the content (`filename`).
    pub filename: Option<String>,
    /// Format of the content (`format`).
    pub format: Option<String>,
    /// Decoding algorithm of the content (`encodingCode`).
    pub encoding_code: Option<String>,
    /// Character set of textual content (`characterSetCode`).
    pub character_set_code: Option<String>,
    /// Location of the content when it is not embedded (`uri`).
    pub uri: Option<String>,
}

impl BinaryObject {
    /// Creates a binary object from content that is already Base64 encoded.
    pub fn new(base64: impl Into<String>, mime_code: impl Into<String>) -> Self {
        Self {
            value: base64.into(),
            mime_code: mime_code.into(),
            filename: None,
            format: None,
            encoding_code: None,
            character_set_code: None,
            uri: None,
        }
    }

    /// Creates a binary object from raw bytes, such as the content of a PDF.
    ///
    /// ```
    /// use ubl_invoice::types::BinaryObject;
    ///
    /// let attachment = BinaryObject::from_bytes(b"%PDF-1.7", "application/pdf")
    ///     .with_filename("invoice.pdf");
    ///
    /// assert_eq!(attachment.value, "JVBERi0xLjc=");
    /// ```
    pub fn from_bytes(bytes: &[u8], mime_code: impl Into<String>) -> Self {
        Self::new(base64::encode(bytes), mime_code)
    }

    /// Decodes the content into raw bytes, for example to save an attachment.
    ///
    /// ```
    /// use ubl_invoice::types::BinaryObject;
    ///
    /// let attachment = BinaryObject::new("JVBERi0xLjc=", "application/pdf");
    ///
    /// assert_eq!(attachment.to_bytes()?, b"%PDF-1.7");
    /// # Ok::<(), ubl_invoice::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidBase64`] when the content is not valid Base64.
    pub fn to_bytes(&self) -> Result<Vec<u8>, Error> {
        base64::decode(&self.value).ok_or_else(|| Error::InvalidBase64 {
            filename: self
                .filename
                .clone()
                .unwrap_or_else(|| "(unnamed)".to_owned()),
        })
    }

    /// Sets the file name of the content.
    #[must_use]
    pub fn with_filename(mut self, filename: impl Into<String>) -> Self {
        self.filename = Some(filename.into());
        self
    }
}

impl XmlElement for BinaryObject {
    fn write(&self, tag: Tag, writer: &mut XmlWriter) {
        writer.leaf(
            tag,
            &[
                ("format", self.format.as_deref()),
                ("mimeCode", Some(&self.mime_code)),
                ("encodingCode", self.encoding_code.as_deref()),
                ("characterSetCode", self.character_set_code.as_deref()),
                ("uri", self.uri.as_deref()),
                ("filename", self.filename.as_deref()),
            ],
            &self.value,
        );
    }

    fn read(element: &Element<'_>) -> Result<Self, Error> {
        Ok(Self {
            value: element.trimmed().to_owned(),
            mime_code: element.required_attr("mimeCode")?,
            filename: element.attr_owned("filename"),
            format: element.attr_owned("format"),
            encoding_code: element.attr_owned("encodingCode"),
            character_set_code: element.attr_owned("characterSetCode"),
            uri: element.attr_owned("uri"),
        })
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;
    use crate::types::test_support::{read, write};
    use crate::xml::cbc;

    #[test]
    fn binary_object_is_written_with_mime_code_and_filename() {
        let object = BinaryObject::new("JVBERi0=", "application/pdf").with_filename("invoice.pdf");

        assert_eq!(
            write(cbc("EmbeddedDocumentBinaryObject"), &object),
            r#"<cbc:EmbeddedDocumentBinaryObject mimeCode="application/pdf" filename="invoice.pdf">JVBERi0=</cbc:EmbeddedDocumentBinaryObject>"#
        );
    }

    #[test]
    fn to_bytes_returns_error_when_the_content_is_not_base64() {
        let object = BinaryObject::new("not base64!", "application/pdf").with_filename("a.pdf");

        let error = object.to_bytes().unwrap_err();

        assert_eq!(
            error.to_string(),
            "the embedded content `a.pdf` is not valid Base64"
        );
    }

    #[test]
    fn binary_object_returns_error_when_mime_code_is_missing() {
        let error = read::<BinaryObject>(
            "<cbc:EmbeddedDocumentBinaryObject>JVBERi0=</cbc:EmbeddedDocumentBinaryObject>",
        )
        .unwrap_err();

        assert_eq!(
            error.to_string(),
            "`EmbeddedDocumentBinaryObject` misses the required attribute `mimeCode`"
        );
    }
}
