//! Textual value types: free text, codes and identifiers.

use crate::Error;
use crate::xml::{Element, Tag, XmlElement, XmlWriter};

/// Free text or a name, optionally tagged with its language
/// (`TextType`, `NameType`).
///
/// ```
/// use ubl_invoice::types::Text;
///
/// let note = Text::from("Payment within 30 days");
///
/// assert_eq!(note.value, "Payment within 30 days");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Text {
    /// The text itself.
    pub value: String,
    /// Language of the text, as an RFC 5646 tag such as `nl` (`languageID`).
    pub language_id: Option<String>,
    /// Locale of the language (`languageLocaleID`).
    pub language_locale_id: Option<String>,
}

impl Text {
    /// Creates text without a language.
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            language_id: None,
            language_locale_id: None,
        }
    }
}

impl<T: Into<String>> From<T> for Text {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}

impl XmlElement for Text {
    fn write(&self, tag: Tag, writer: &mut XmlWriter) {
        writer.leaf(
            tag,
            &[
                ("languageID", self.language_id.as_deref()),
                ("languageLocaleID", self.language_locale_id.as_deref()),
            ],
            &self.value,
        );
    }

    fn read(element: &Element<'_>) -> Result<Self, Error> {
        Ok(Self {
            // `TextType` is an `xsd:string`, where whitespace is significant,
            // so the text is kept exactly as written.
            value: element.text().to_owned(),
            language_id: element.attr_owned("languageID"),
            language_locale_id: element.attr_owned("languageLocaleID"),
        })
    }
}

/// A value taken from a code list, such as a currency or a country
/// (`CodeType`).
///
/// The attributes identify the code list. Most profiles, Peppol included, fix
/// the list per element and leave the attributes out.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Code {
    /// The code itself, such as `EUR` or `380`.
    pub value: String,
    /// Identifier of the code list (`listID`).
    pub list_id: Option<String>,
    /// Identifier of the agency that maintains the list (`listAgencyID`).
    pub list_agency_id: Option<String>,
    /// Name of the agency that maintains the list (`listAgencyName`).
    pub list_agency_name: Option<String>,
    /// Name of the code list (`listName`).
    pub list_name: Option<String>,
    /// Version of the code list (`listVersionID`).
    pub list_version_id: Option<String>,
    /// Text equivalent of the code (`name`).
    pub name: Option<String>,
    /// Language of [`Code::name`] (`languageID`).
    pub language_id: Option<String>,
    /// Location of the code list (`listURI`).
    pub list_uri: Option<String>,
    /// Location of the scheme the code list is based on (`listSchemeURI`).
    pub list_scheme_uri: Option<String>,
}

impl Code {
    /// Creates a code without code list attributes.
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            ..Self::default()
        }
    }
}

impl<T: Into<String>> From<T> for Code {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}

impl XmlElement for Code {
    fn write(&self, tag: Tag, writer: &mut XmlWriter) {
        writer.leaf(
            tag,
            &[
                ("listID", self.list_id.as_deref()),
                ("listAgencyID", self.list_agency_id.as_deref()),
                ("listAgencyName", self.list_agency_name.as_deref()),
                ("listName", self.list_name.as_deref()),
                ("listVersionID", self.list_version_id.as_deref()),
                ("name", self.name.as_deref()),
                ("languageID", self.language_id.as_deref()),
                ("listURI", self.list_uri.as_deref()),
                ("listSchemeURI", self.list_scheme_uri.as_deref()),
            ],
            &self.value,
        );
    }

    fn read(element: &Element<'_>) -> Result<Self, Error> {
        Ok(Self {
            value: element.trimmed().to_owned(),
            list_id: element.attr_owned("listID"),
            list_agency_id: element.attr_owned("listAgencyID"),
            list_agency_name: element.attr_owned("listAgencyName"),
            list_name: element.attr_owned("listName"),
            list_version_id: element.attr_owned("listVersionID"),
            name: element.attr_owned("name"),
            language_id: element.attr_owned("languageID"),
            list_uri: element.attr_owned("listURI"),
            list_scheme_uri: element.attr_owned("listSchemeURI"),
        })
    }
}

/// A value that identifies one thing within a scheme, such as an invoice
/// number, a VAT number or a Peppol endpoint (`IdentifierType`).
///
/// ```
/// use ubl_invoice::types::Identifier;
///
/// let endpoint = Identifier::with_scheme("0123456789", "0208");
///
/// assert_eq!(endpoint.scheme_id.as_deref(), Some("0208"));
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Identifier {
    /// The identifier itself.
    pub value: String,
    /// Identifier of the scheme, such as an EAS or ICD code (`schemeID`).
    pub scheme_id: Option<String>,
    /// Name of the scheme (`schemeName`).
    pub scheme_name: Option<String>,
    /// Identifier of the agency that maintains the scheme (`schemeAgencyID`).
    pub scheme_agency_id: Option<String>,
    /// Name of the agency that maintains the scheme (`schemeAgencyName`).
    pub scheme_agency_name: Option<String>,
    /// Version of the scheme (`schemeVersionID`).
    pub scheme_version_id: Option<String>,
    /// Location of the scheme data (`schemeDataURI`).
    pub scheme_data_uri: Option<String>,
    /// Location of the scheme (`schemeURI`).
    pub scheme_uri: Option<String>,
}

impl Identifier {
    /// Creates an identifier without scheme attributes.
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            ..Self::default()
        }
    }

    /// Creates an identifier within the given scheme.
    pub fn with_scheme(value: impl Into<String>, scheme_id: impl Into<String>) -> Self {
        Self {
            scheme_id: Some(scheme_id.into()),
            ..Self::new(value)
        }
    }
}

impl<T: Into<String>> From<T> for Identifier {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}

impl XmlElement for Identifier {
    fn write(&self, tag: Tag, writer: &mut XmlWriter) {
        writer.leaf(
            tag,
            &[
                ("schemeID", self.scheme_id.as_deref()),
                ("schemeName", self.scheme_name.as_deref()),
                ("schemeAgencyID", self.scheme_agency_id.as_deref()),
                ("schemeAgencyName", self.scheme_agency_name.as_deref()),
                ("schemeVersionID", self.scheme_version_id.as_deref()),
                ("schemeDataURI", self.scheme_data_uri.as_deref()),
                ("schemeURI", self.scheme_uri.as_deref()),
            ],
            &self.value,
        );
    }

    fn read(element: &Element<'_>) -> Result<Self, Error> {
        Ok(Self {
            value: element.trimmed().to_owned(),
            scheme_id: element.attr_owned("schemeID"),
            scheme_name: element.attr_owned("schemeName"),
            scheme_agency_id: element.attr_owned("schemeAgencyID"),
            scheme_agency_name: element.attr_owned("schemeAgencyName"),
            scheme_version_id: element.attr_owned("schemeVersionID"),
            scheme_data_uri: element.attr_owned("schemeDataURI"),
            scheme_uri: element.attr_owned("schemeURI"),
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
    fn text_is_written_with_its_language() {
        let text = Text {
            language_id: Some("nl".to_owned()),
            ..Text::new("Betaling binnen 30 dagen")
        };

        assert_eq!(
            write(cbc("Note"), &text),
            r#"<cbc:Note languageID="nl">Betaling binnen 30 dagen</cbc:Note>"#
        );
    }

    #[test]
    fn text_keeps_surrounding_whitespace_when_read() {
        let text: Text = read("<cbc:Note> indented </cbc:Note>").unwrap();

        assert_eq!(text.value, " indented ");
    }

    #[test]
    fn code_is_written_with_its_list() {
        let code = Code {
            list_id: Some("ISO3166-1:Alpha2".to_owned()),
            ..Code::new("BE")
        };

        assert_eq!(
            write(cbc("IdentificationCode"), &code),
            r#"<cbc:IdentificationCode listID="ISO3166-1:Alpha2">BE</cbc:IdentificationCode>"#
        );
    }

    #[test]
    fn code_drops_surrounding_whitespace_when_read() {
        let code: Code =
            read("<cbc:DocumentCurrencyCode>\n  EUR\n</cbc:DocumentCurrencyCode>").unwrap();

        assert_eq!(code, Code::new("EUR"));
    }

    #[test]
    fn identifier_is_written_with_its_scheme() {
        let identifier = Identifier::with_scheme("0123456789", "0208");

        assert_eq!(
            write(cbc("EndpointID"), &identifier),
            r#"<cbc:EndpointID schemeID="0208">0123456789</cbc:EndpointID>"#
        );
    }

    #[test]
    fn identifier_reads_the_scheme_name() {
        let identifier: Identifier =
            read(r#"<cbc:ID schemeID="0208" schemeName="KBO">0123456789</cbc:ID>"#).unwrap();

        assert_eq!(identifier.scheme_name.as_deref(), Some("KBO"));
    }
}
