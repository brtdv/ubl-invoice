//! Dates and times.

use chrono::{FixedOffset, NaiveDate, NaiveTime, Offset as _, Utc};

use crate::Error;
use crate::xml::{Element, Tag, XmlElement, XmlWriter};

/// A calendar date (`DateType`).
///
/// `xsd:date` allows a time zone suffix, but EN 16931 forbids it and it has no
/// practical meaning on an invoice. A suffix is therefore accepted when
/// reading and dropped.
pub type Date = NaiveDate;

const DATE_FORMAT: &str = "%Y-%m-%d";
/// Length of `YYYY-MM-DD`, the part of an `xsd:date` before any time zone.
const DATE_LENGTH: usize = 10;

impl XmlElement for Date {
    fn write(&self, tag: Tag, writer: &mut XmlWriter) {
        writer.leaf(tag, &[], &self.format(DATE_FORMAT).to_string());
    }

    fn read(element: &Element<'_>) -> Result<Self, Error> {
        let text = element.trimmed();
        let date = text.get(..DATE_LENGTH).unwrap_or(text);
        NaiveDate::parse_from_str(date, DATE_FORMAT).map_err(|_| element.invalid_value("date"))
    }
}

/// A time of day, optionally in a time zone (`TimeType`).
///
/// ```
/// use chrono::NaiveTime;
/// use ubl_invoice::types::Time;
///
/// let time = Time::from(NaiveTime::from_hms_opt(14, 30, 0).unwrap());
///
/// assert_eq!(time.to_string(), "14:30:00");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Time {
    /// The local time of day.
    pub time: NaiveTime,
    /// Offset from UTC, when the document states one.
    pub offset: Option<FixedOffset>,
}

impl From<NaiveTime> for Time {
    fn from(time: NaiveTime) -> Self {
        Self { time, offset: None }
    }
}

impl std::fmt::Display for Time {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}", self.time.format("%H:%M:%S%.f"))?;
        match self.offset {
            None => Ok(()),
            Some(offset) if offset.local_minus_utc() == 0 => formatter.write_str("Z"),
            Some(offset) => write!(formatter, "{offset}"),
        }
    }
}

impl std::str::FromStr for Time {
    type Err = chrono::ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let (time, offset) = split_offset(text)?;
        Ok(Self {
            time: NaiveTime::parse_from_str(time, "%H:%M:%S%.f")?,
            offset,
        })
    }
}

/// Splits an `xsd:time` into the time of day and its optional UTC offset.
fn split_offset(text: &str) -> Result<(&str, Option<FixedOffset>), chrono::ParseError> {
    if let Some(time) = text.strip_suffix('Z') {
        return Ok((time, Some(Utc.fix())));
    }
    // An offset is written as `+hh:mm` or `-hh:mm`. The time itself holds no
    // sign, so the last sign in the text marks where the offset starts.
    match text.rfind(['+', '-']) {
        Some(start) => {
            let (time, offset) = text.split_at(start);
            Ok((time, Some(offset.parse()?)))
        }
        None => Ok((text, None)),
    }
}

impl XmlElement for Time {
    fn write(&self, tag: Tag, writer: &mut XmlWriter) {
        writer.leaf(tag, &[], &self.to_string());
    }

    fn read(element: &Element<'_>) -> Result<Self, Error> {
        element
            .trimmed()
            .parse()
            .map_err(|_| element.invalid_value("time"))
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;
    use crate::types::test_support::{read, write};
    use crate::xml::cbc;

    fn half_past_two() -> NaiveTime {
        NaiveTime::from_hms_opt(14, 30, 0).unwrap()
    }

    #[test]
    fn date_is_written_as_iso_8601() {
        let date = NaiveDate::from_ymd_opt(2026, 3, 9).unwrap();

        assert_eq!(
            write(cbc("IssueDate"), &date),
            "<cbc:IssueDate>2026-03-09</cbc:IssueDate>"
        );
    }

    #[test]
    fn date_drops_a_time_zone_suffix_when_read() {
        let date: Date = read("<cbc:IssueDate>2026-03-09+01:00</cbc:IssueDate>").unwrap();

        assert_eq!(date, NaiveDate::from_ymd_opt(2026, 3, 9).unwrap());
    }

    #[test]
    fn date_returns_error_when_text_is_not_a_date() {
        let error = read::<Date>("<cbc:IssueDate>09/03/2026</cbc:IssueDate>").unwrap_err();

        assert_eq!(
            error.to_string(),
            "`IssueDate` holds `09/03/2026`, which is not a valid date"
        );
    }

    #[test]
    fn time_is_written_without_offset_when_none_is_set() {
        let time = Time::from(half_past_two());

        assert_eq!(
            write(cbc("IssueTime"), &time),
            "<cbc:IssueTime>14:30:00</cbc:IssueTime>"
        );
    }

    #[test]
    fn time_reads_utc_marker() {
        let time: Time = read("<cbc:IssueTime>14:30:00Z</cbc:IssueTime>").unwrap();

        assert_eq!(time.offset.map(|offset| offset.local_minus_utc()), Some(0));
    }

    #[test]
    fn time_round_trips_a_positive_offset() {
        let time: Time = read("<cbc:IssueTime>14:30:00+01:00</cbc:IssueTime>").unwrap();

        assert_eq!(time.to_string(), "14:30:00+01:00");
    }

    #[test]
    fn time_reads_fractional_seconds() {
        let time: Time = read("<cbc:IssueTime>14:30:00.250</cbc:IssueTime>").unwrap();

        assert_eq!(
            time.time,
            NaiveTime::from_hms_milli_opt(14, 30, 0, 250).unwrap()
        );
    }

    #[test]
    fn time_returns_error_when_text_is_not_a_time() {
        let error = read::<Time>("<cbc:IssueTime>half past two</cbc:IssueTime>").unwrap_err();

        assert_eq!(
            error.to_string(),
            "`IssueTime` holds `half past two`, which is not a valid time"
        );
    }
}
