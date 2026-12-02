//! Numeric value types: amounts, measures, quantities and plain numbers.

use std::str::FromStr;

use rust_decimal::Decimal;

use crate::Error;
use crate::xml::{Element, Tag, XmlElement, XmlWriter};

/// Parses an `xsd:decimal`.
///
/// Amounts are kept as [`Decimal`] rather than a float: `0.1 + 0.2` has to be
/// `0.3` on an invoice, and the number of decimals a sender wrote has to
/// survive a round trip.
fn read_decimal(element: &Element<'_>) -> Result<Decimal, Error> {
    Decimal::from_str(element.trimmed()).map_err(|_| element.invalid_value("decimal"))
}

/// A monetary amount in a given currency (`AmountType`).
///
/// The value is written with exactly the decimals it holds, so use
/// [`Decimal::round_dp`] or a scaled constructor to control them:
///
/// ```
/// use rust_decimal::Decimal;
/// use ubl_invoice::types::Amount;
///
/// let amount = Amount::new(Decimal::new(12_100, 2), "EUR");
///
/// assert_eq!(amount.value.to_string(), "121.00");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Amount {
    /// The amount itself.
    pub value: Decimal,
    /// ISO 4217 code of the currency, written as the `currencyID` attribute.
    pub currency_id: String,
    /// Version of the currency code list (`currencyCodeListVersionID`).
    pub currency_code_list_version_id: Option<String>,
}

impl Amount {
    /// Creates an amount in the given currency.
    pub fn new(value: impl Into<Decimal>, currency_id: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            currency_id: currency_id.into(),
            currency_code_list_version_id: None,
        }
    }
}

impl XmlElement for Amount {
    fn write(&self, tag: Tag, writer: &mut XmlWriter) {
        writer.leaf(
            tag,
            &[
                ("currencyID", Some(&self.currency_id)),
                (
                    "currencyCodeListVersionID",
                    self.currency_code_list_version_id.as_deref(),
                ),
            ],
            &self.value.to_string(),
        );
    }

    fn read(element: &Element<'_>) -> Result<Self, Error> {
        Ok(Self {
            value: read_decimal(element)?,
            currency_id: element.required_attr("currencyID")?,
            currency_code_list_version_id: element.attr_owned("currencyCodeListVersionID"),
        })
    }
}

/// A measured value with its unit, such as a weight or a duration (`MeasureType`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Measure {
    /// The measured value.
    pub value: Decimal,
    /// UN/ECE Recommendation 20 code of the unit, written as `unitCode`.
    pub unit_code: String,
    /// Version of the unit code list (`unitCodeListVersionID`).
    pub unit_code_list_version_id: Option<String>,
}

impl Measure {
    /// Creates a measure in the given unit.
    pub fn new(value: impl Into<Decimal>, unit_code: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            unit_code: unit_code.into(),
            unit_code_list_version_id: None,
        }
    }
}

impl XmlElement for Measure {
    fn write(&self, tag: Tag, writer: &mut XmlWriter) {
        writer.leaf(
            tag,
            &[
                ("unitCode", Some(&self.unit_code)),
                (
                    "unitCodeListVersionID",
                    self.unit_code_list_version_id.as_deref(),
                ),
            ],
            &self.value.to_string(),
        );
    }

    fn read(element: &Element<'_>) -> Result<Self, Error> {
        Ok(Self {
            value: read_decimal(element)?,
            unit_code: element.required_attr("unitCode")?,
            unit_code_list_version_id: element.attr_owned("unitCodeListVersionID"),
        })
    }
}

/// A counted number of units, such as the invoiced quantity (`QuantityType`).
///
/// Unlike a [`Measure`], the schema leaves the unit optional.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quantity {
    /// The number of units.
    pub value: Decimal,
    /// UN/ECE Recommendation 20 code of the unit, written as `unitCode`.
    pub unit_code: Option<String>,
    /// Identifier of the unit code list (`unitCodeListID`).
    pub unit_code_list_id: Option<String>,
    /// Identifier of the agency that maintains the list (`unitCodeListAgencyID`).
    pub unit_code_list_agency_id: Option<String>,
    /// Name of the agency that maintains the list (`unitCodeListAgencyName`).
    pub unit_code_list_agency_name: Option<String>,
}

impl Quantity {
    /// Creates a quantity without a unit.
    pub fn new(value: impl Into<Decimal>) -> Self {
        Self {
            value: value.into(),
            unit_code: None,
            unit_code_list_id: None,
            unit_code_list_agency_id: None,
            unit_code_list_agency_name: None,
        }
    }

    /// Creates a quantity in the given unit, such as `C62` for "one".
    pub fn with_unit(value: impl Into<Decimal>, unit_code: impl Into<String>) -> Self {
        Self {
            unit_code: Some(unit_code.into()),
            ..Self::new(value)
        }
    }
}

impl<T: Into<Decimal>> From<T> for Quantity {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}

impl XmlElement for Quantity {
    fn write(&self, tag: Tag, writer: &mut XmlWriter) {
        writer.leaf(
            tag,
            &[
                ("unitCode", self.unit_code.as_deref()),
                ("unitCodeListID", self.unit_code_list_id.as_deref()),
                (
                    "unitCodeListAgencyID",
                    self.unit_code_list_agency_id.as_deref(),
                ),
                (
                    "unitCodeListAgencyName",
                    self.unit_code_list_agency_name.as_deref(),
                ),
            ],
            &self.value.to_string(),
        );
    }

    fn read(element: &Element<'_>) -> Result<Self, Error> {
        Ok(Self {
            value: read_decimal(element)?,
            unit_code: element.attr_owned("unitCode"),
            unit_code_list_id: element.attr_owned("unitCodeListID"),
            unit_code_list_agency_id: element.attr_owned("unitCodeListAgencyID"),
            unit_code_list_agency_name: element.attr_owned("unitCodeListAgencyName"),
        })
    }
}

/// A number without unit: a percentage, a rate or a factor
/// (`NumericType`, `PercentType`, `RateType`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Numeric {
    /// The number itself. A percentage of 21% is the value `21`.
    pub value: Decimal,
    /// Free-form description of the number format (`format`). Rarely used.
    pub format: Option<String>,
}

impl Numeric {
    /// Creates a number without a format description.
    pub fn new(value: impl Into<Decimal>) -> Self {
        Self {
            value: value.into(),
            format: None,
        }
    }
}

impl<T: Into<Decimal>> From<T> for Numeric {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}

impl XmlElement for Numeric {
    fn write(&self, tag: Tag, writer: &mut XmlWriter) {
        writer.leaf(
            tag,
            &[("format", self.format.as_deref())],
            &self.value.to_string(),
        );
    }

    fn read(element: &Element<'_>) -> Result<Self, Error> {
        Ok(Self {
            value: read_decimal(element)?,
            format: element.attr_owned("format"),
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
    fn amount_is_written_with_its_currency_and_decimals() {
        let amount = Amount::new(Decimal::new(12_100, 2), "EUR");

        assert_eq!(
            write(cbc("PayableAmount"), &amount),
            r#"<cbc:PayableAmount currencyID="EUR">121.00</cbc:PayableAmount>"#
        );
    }

    #[test]
    fn amount_keeps_the_decimals_it_was_read_with() {
        let amount: Amount =
            read(r#"<cbc:TaxAmount currencyID="EUR">2.10</cbc:TaxAmount>"#).unwrap();

        assert_eq!(amount, Amount::new(Decimal::new(210, 2), "EUR"));
    }

    #[test]
    fn amount_returns_error_when_currency_is_missing() {
        let error = read::<Amount>("<cbc:TaxAmount>2.10</cbc:TaxAmount>").unwrap_err();

        assert_eq!(
            error.to_string(),
            "`TaxAmount` misses the required attribute `currencyID`"
        );
    }

    #[test]
    fn amount_returns_error_when_text_is_not_a_decimal() {
        let error =
            read::<Amount>(r#"<cbc:TaxAmount currencyID="EUR">2,10</cbc:TaxAmount>"#).unwrap_err();

        assert_eq!(
            error.to_string(),
            "`TaxAmount` holds `2,10`, which is not a valid decimal"
        );
    }

    #[test]
    fn quantity_is_written_with_its_unit() {
        let quantity = Quantity::with_unit(3, "C62");

        assert_eq!(
            write(cbc("InvoicedQuantity"), &quantity),
            r#"<cbc:InvoicedQuantity unitCode="C62">3</cbc:InvoicedQuantity>"#
        );
    }

    #[test]
    fn quantity_reads_the_unit_code_list() {
        let quantity: Quantity = read(
            r#"<cbc:BaseQuantity unitCode="C62" unitCodeListID="UNECERec20">1</cbc:BaseQuantity>"#,
        )
        .unwrap();

        assert_eq!(quantity.unit_code_list_id.as_deref(), Some("UNECERec20"));
    }

    #[test]
    fn measure_returns_error_when_unit_is_missing() {
        let error =
            read::<Measure>("<cbc:GrossWeightMeasure>2</cbc:GrossWeightMeasure>").unwrap_err();

        assert_eq!(
            error.to_string(),
            "`GrossWeightMeasure` misses the required attribute `unitCode`"
        );
    }

    #[test]
    fn numeric_is_written_without_attributes_by_default() {
        let percent = Numeric::from(21);

        assert_eq!(
            write(cbc("Percent"), &percent),
            "<cbc:Percent>21</cbc:Percent>"
        );
    }
}
