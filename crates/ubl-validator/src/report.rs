//! The outcome of validating one document.

use std::fmt;

/// How serious a broken rule is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Severity {
    /// The document is invalid; a Peppol access point rejects it.
    Fatal,
    /// The document is accepted, but something deserves attention.
    Warning,
}

impl fmt::Display for Severity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Fatal => "fatal",
            Self::Warning => "warning",
        })
    }
}

/// One rule that a document breaks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// Identifier of the rule, such as `BR-CO-10` or `PEPPOL-EN16931-R001`.
    pub rule_id: String,
    /// Whether the document is invalid or merely questionable.
    pub severity: Severity,
    /// The explanation that ships with the rule.
    pub message: String,
    /// Path to the element the rule was checked on, such as
    /// `/Invoice/cac:InvoiceLine[2]`.
    pub location: String,
    /// The XPath test that did not hold.
    pub test: String,
    /// Name of the rule set the rule comes from.
    pub rule_set: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "[{}] {} at {}: {}",
            self.severity, self.rule_id, self.location, self.message
        )
    }
}

/// A rule that could not be checked on a document.
///
/// This happens when a test hits a value it cannot work with, for example
/// `xs:decimal(cbc:Amount)` on an amount that is not a number. The document
/// is then invalid in a way the rule did not anticipate, which usually means
/// it would not pass schema validation either.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvaluationError {
    /// Identifier of the rule that could not be checked.
    pub rule_id: String,
    /// Path to the element the rule was checked on.
    pub location: String,
    /// The message of the XPath engine.
    pub reason: String,
    /// Name of the rule set the rule comes from.
    pub rule_set: String,
}

impl fmt::Display for EvaluationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "[error] {} at {}: could not be evaluated: {}",
            self.rule_id, self.location, self.reason
        )
    }
}

/// Everything a validation found in one document.
///
/// ```
/// use ubl_validator::Report;
///
/// let report = Report::default();
///
/// assert!(report.is_valid());
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    /// The rules the document breaks, in the order the rule sets list them.
    pub findings: Vec<Finding>,
    /// The rules that could not be checked.
    pub evaluation_errors: Vec<EvaluationError>,
}

impl Report {
    /// Tells whether the document passes: no fatal finding and no rule that
    /// could not be checked. Warnings do not make a document invalid.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.fatals().next().is_none() && self.evaluation_errors.is_empty()
    }

    /// The findings that make the document invalid.
    pub fn fatals(&self) -> impl Iterator<Item = &Finding> {
        self.with_severity(Severity::Fatal)
    }

    /// The findings that do not make the document invalid.
    pub fn warnings(&self) -> impl Iterator<Item = &Finding> {
        self.with_severity(Severity::Warning)
    }

    /// Tells whether the document breaks the rule with the given identifier.
    #[must_use]
    pub fn breaks(&self, rule_id: &str) -> bool {
        self.findings
            .iter()
            .any(|finding| finding.rule_id == rule_id)
    }

    fn with_severity(&self, severity: Severity) -> impl Iterator<Item = &Finding> {
        self.findings
            .iter()
            .filter(move |finding| finding.severity == severity)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finding(rule_id: &str, severity: Severity) -> Finding {
        Finding {
            rule_id: rule_id.to_owned(),
            severity,
            message: "Something is off.".to_owned(),
            location: "/Invoice".to_owned(),
            test: "false()".to_owned(),
            rule_set: "test".to_owned(),
        }
    }

    #[test]
    fn report_is_valid_when_it_only_holds_warnings() {
        let report = Report {
            findings: vec![finding("BR-51", Severity::Warning)],
            ..Report::default()
        };

        assert!(report.is_valid());
    }

    #[test]
    fn report_is_invalid_when_it_holds_a_fatal_finding() {
        let report = Report {
            findings: vec![finding("BR-01", Severity::Fatal)],
            ..Report::default()
        };

        assert!(!report.is_valid());
    }

    #[test]
    fn report_is_invalid_when_a_rule_could_not_be_checked() {
        let report = Report {
            evaluation_errors: vec![EvaluationError {
                rule_id: "BR-CO-10".to_owned(),
                location: "/Invoice".to_owned(),
                reason: "not a number".to_owned(),
                rule_set: "test".to_owned(),
            }],
            ..Report::default()
        };

        assert!(!report.is_valid());
    }

    #[test]
    fn finding_is_displayed_on_one_line() {
        let line = finding("BR-01", Severity::Fatal).to_string();

        assert_eq!(line, "[fatal] BR-01 at /Invoice: Something is off.");
    }
}
