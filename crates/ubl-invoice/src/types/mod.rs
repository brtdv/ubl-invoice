//! The value types that UBL leaf elements are built from.
//!
//! UBL declares hundreds of `cbc` elements, but each one is an instance of a
//! handful of data types: an amount, a code, an identifier and so on. This
//! module holds one Rust type per UBL data type. Every type keeps the
//! attributes the schema allows, so reading a document and writing it back
//! loses nothing.
//!
//! | UBL data type | Rust type |
//! |---|---|
//! | `AmountType` | [`Amount`] |
//! | `BinaryObjectType` | [`BinaryObject`] |
//! | `CodeType` | [`Code`] |
//! | `DateType` | [`Date`] |
//! | `IdentifierType` | [`Identifier`] |
//! | `IndicatorType` | `bool` |
//! | `MeasureType` | [`Measure`] |
//! | `NumericType`, `PercentType`, `RateType` | [`Numeric`] |
//! | `QuantityType` | [`Quantity`] |
//! | `TextType`, `NameType` | [`Text`] |
//! | `TimeType` | [`Time`] |

mod base64;
mod binary;
mod number;
mod temporal;
mod text;

pub use binary::BinaryObject;
pub use number::{Amount, Measure, Numeric, Quantity};
pub use temporal::{Date, Time};
pub use text::{Code, Identifier, Text};

use crate::Error;
use crate::xml::{Element, Tag, XmlElement, XmlWriter};

// `IndicatorType` is an `xsd:boolean` without attributes, so a plain `bool`
// models it completely.
impl XmlElement for bool {
    fn write(&self, tag: Tag, writer: &mut XmlWriter) {
        writer.leaf(tag, &[], if *self { "true" } else { "false" });
    }

    fn read(element: &Element<'_>) -> Result<Self, Error> {
        match element.trimmed() {
            "true" | "1" => Ok(true),
            "false" | "0" => Ok(false),
            _ => Err(element.invalid_value("boolean")),
        }
    }
}

#[cfg(test)]
pub(crate) mod test_support {
    //! Helpers shared by the unit tests of the value types.

    use crate::Error;
    use crate::xml::{Tag, XmlElement, XmlWriter, parse};

    const NAMESPACES: &str = concat!(
        " xmlns:cbc=\"urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2\"",
        " xmlns:cac=\"urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2\"",
    );

    /// Writes a single value as an XML fragment, without trailing newline.
    pub(crate) fn write<T: XmlElement>(tag: Tag, value: &T) -> String {
        let mut writer = XmlWriter::default();
        writer.one(tag, value);
        writer.finish().trim_end().to_owned()
    }

    /// Reads a value from a fragment such as `<cbc:ID>1</cbc:ID>`.
    pub(crate) fn read<T: XmlElement>(fragment: &str) -> Result<T, Error> {
        // The fragment uses the `cbc` and `cac` prefixes, so they are declared
        // on its first start tag to make it a well-formed document.
        let end_of_name = fragment
            .find(|character: char| {
                character == '>' || character == '/' || character.is_whitespace()
            })
            .unwrap_or(fragment.len());
        let (name, rest) = fragment.split_at(end_of_name);
        let document = format!("{name}{NAMESPACES}{rest}");
        T::read(&parse(&document)?)
    }
}

#[cfg(test)]
mod tests {
    use super::test_support::{read, write};
    use crate::xml::cbc;

    #[test]
    fn bool_is_written_as_true_or_false() {
        assert_eq!(
            write(cbc("CopyIndicator"), &true),
            "<cbc:CopyIndicator>true</cbc:CopyIndicator>"
        );
    }

    #[test]
    fn bool_is_read_from_the_numeric_form() {
        let value: bool = read("<cbc:CopyIndicator>1</cbc:CopyIndicator>").unwrap();

        assert!(value);
    }

    #[test]
    fn bool_returns_error_when_text_is_not_a_boolean() {
        let error = read::<bool>("<cbc:CopyIndicator>yes</cbc:CopyIndicator>").unwrap_err();

        assert_eq!(
            error.to_string(),
            "`CopyIndicator` holds `yes`, which is not a valid boolean"
        );
    }
}
