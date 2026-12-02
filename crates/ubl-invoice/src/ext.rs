//! UBL extensions: content from outside the UBL schema carried inside a document.

use crate::Error;
use crate::types::{Code, Identifier, Text};
use crate::xml::{Element, Tag, XmlElement, XmlWriter, cbc, ext};

/// One `ext:UBLExtension`: a slot for content that UBL itself does not define.
///
/// Countries and communities use extensions for data their rules need on top
/// of UBL, such as a digital signature or national tax fields. The schema
/// allows any XML inside `ext:ExtensionContent`, so the content is kept as a
/// raw XML fragment.
///
/// Namespace prefixes used in the fragment have to be declared either in the
/// fragment itself or on the document root, see
/// [`WriteOptions::namespace`](crate::WriteOptions::namespace).
///
/// ```
/// use ubl_invoice::ext::UblExtension;
///
/// let extension = UblExtension::new(r#"<x:Stamp xmlns:x="urn:example">42</x:Stamp>"#);
///
/// assert!(extension.content.contains("Stamp"));
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UblExtension {
    /// An identifier for the extension assigned by the creator of the extension.
    pub id: Option<Identifier>,
    /// A name for the extension assigned by the creator of the extension.
    pub name: Option<Text>,
    /// An agency responsible for the definition of the extension.
    pub extension_agency_id: Option<Identifier>,
    /// The name of the agency responsible for the extension.
    pub extension_agency_name: Option<Text>,
    /// The version of the extension.
    pub extension_version_id: Option<Identifier>,
    /// A URI for the agency responsible for the extension.
    pub extension_agency_uri: Option<Identifier>,
    /// A URI for the extension.
    pub extension_uri: Option<Identifier>,
    /// A code for the reason the extension is included in the document.
    pub extension_reason_code: Option<Code>,
    /// A description of the reason the extension is included in the document.
    pub extension_reason: Option<Text>,
    /// The raw XML inside `ext:ExtensionContent`.
    pub content: String,
}

impl UblExtension {
    /// Creates an extension from a raw XML fragment.
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            ..Self::default()
        }
    }
}

impl XmlElement for UblExtension {
    fn write(&self, tag: Tag, writer: &mut XmlWriter) {
        writer.nested(tag, &[], |writer| {
            writer.opt(cbc("ID"), self.id.as_ref());
            writer.opt(cbc("Name"), self.name.as_ref());
            writer.opt(ext("ExtensionAgencyID"), self.extension_agency_id.as_ref());
            writer.opt(
                ext("ExtensionAgencyName"),
                self.extension_agency_name.as_ref(),
            );
            writer.opt(
                ext("ExtensionVersionID"),
                self.extension_version_id.as_ref(),
            );
            writer.opt(
                ext("ExtensionAgencyURI"),
                self.extension_agency_uri.as_ref(),
            );
            writer.opt(ext("ExtensionURI"), self.extension_uri.as_ref());
            writer.opt(
                ext("ExtensionReasonCode"),
                self.extension_reason_code.as_ref(),
            );
            writer.opt(ext("ExtensionReason"), self.extension_reason.as_ref());
            writer.nested(ext("ExtensionContent"), &[], |writer| {
                writer.raw(&self.content);
            });
        });
    }

    fn read(element: &Element<'_>) -> Result<Self, Error> {
        let content =
            element
                .first(ext("ExtensionContent"))
                .ok_or_else(|| Error::MissingElement {
                    parent: element.local().to_owned(),
                    element: ext("ExtensionContent").qualified(),
                })?;

        Ok(Self {
            id: element.opt(cbc("ID"))?,
            name: element.opt(cbc("Name"))?,
            extension_agency_id: element.opt(ext("ExtensionAgencyID"))?,
            extension_agency_name: element.opt(ext("ExtensionAgencyName"))?,
            extension_version_id: element.opt(ext("ExtensionVersionID"))?,
            extension_agency_uri: element.opt(ext("ExtensionAgencyURI"))?,
            extension_uri: element.opt(ext("ExtensionURI"))?,
            extension_reason_code: element.opt(ext("ExtensionReasonCode"))?,
            extension_reason: element.opt(ext("ExtensionReason"))?,
            content: content.inner_xml().trim().to_owned(),
        })
    }
}

/// Writes the `ext:UBLExtensions` wrapper, which the schema only allows when
/// it holds at least one extension.
pub(crate) fn write_extensions(extensions: &[UblExtension], writer: &mut XmlWriter) {
    if extensions.is_empty() {
        return;
    }
    writer.nested(ext("UBLExtensions"), &[], |writer| {
        writer.many(ext("UBLExtension"), extensions);
    });
}

/// Reads the extensions of a document, which sit one level down in the
/// `ext:UBLExtensions` wrapper.
pub(crate) fn read_extensions(document: &Element<'_>) -> Result<Vec<UblExtension>, Error> {
    match document.first(ext("UBLExtensions")) {
        Some(wrapper) => wrapper.many(ext("UBLExtension")),
        None => Ok(Vec::new()),
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;
    use crate::types::test_support::write;

    #[test]
    fn extension_is_written_with_its_raw_content() {
        let extension = UblExtension::new("<x:Stamp>42</x:Stamp>");

        assert_eq!(
            write(ext("UBLExtension"), &extension),
            "<ext:UBLExtension>\n  <ext:ExtensionContent>\n    <x:Stamp>42</x:Stamp>\n  </ext:ExtensionContent>\n</ext:UBLExtension>"
        );
    }

    #[test]
    fn write_extensions_writes_nothing_when_there_are_none() {
        let mut writer = XmlWriter::default();

        write_extensions(&[], &mut writer);

        assert_eq!(writer.finish(), "");
    }
}
