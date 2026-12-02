//! Loads a Schematron file into plain data.
//!
//! Only the part of ISO Schematron that the EN 16931 and Peppol rule sets use
//! is implemented: namespaces, `let` variables on three levels, patterns,
//! rules with asserts and reports, and functions written in XSLT. Anything
//! else is rejected, see [`Error::UnsupportedSchematron`].

use roxmltree::{Document, Node};

use crate::report::Severity;
use crate::{Error, xslt};

const SCHEMATRON: &str = "http://purl.oclc.org/dsdl/schematron";
const XSLT: &str = "http://www.w3.org/1999/XSL/Transform";

/// A named expression, declared with `<let>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Let {
    pub(crate) name: String,
    pub(crate) value: String,
}

/// Whether a check complains when its test fails or when it holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CheckKind {
    /// `<assert>`: the test has to hold.
    Assert,
    /// `<report>`: the test must not hold.
    Report,
}

/// One `<assert>` or `<report>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Check {
    pub(crate) id: String,
    pub(crate) kind: CheckKind,
    pub(crate) severity: Severity,
    pub(crate) test: String,
    pub(crate) message: String,
}

/// A `<rule>`: the checks that apply to the nodes its context matches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Rule {
    pub(crate) context: String,
    pub(crate) lets: Vec<Let>,
    pub(crate) checks: Vec<Check>,
}

/// A `<pattern>`: an ordered list of rules. A node is checked by the first
/// rule of a pattern whose context matches it, and by no later one.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Pattern {
    pub(crate) lets: Vec<Let>,
    pub(crate) rules: Vec<Rule>,
}

/// A function defined by the rule set, translated to an XPath inline function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Function {
    /// The name as used in the tests, such as `u:gln`.
    pub(crate) name: String,
    /// An XPath 3.1 inline function expression.
    pub(crate) xpath: String,
}

/// A complete Schematron schema.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Schema {
    /// Prefix and URI of every declared namespace.
    pub(crate) namespaces: Vec<(String, String)>,
    pub(crate) lets: Vec<Let>,
    pub(crate) functions: Vec<Function>,
    pub(crate) patterns: Vec<Pattern>,
}

impl Schema {
    /// Parses the text of a Schematron file.
    pub(crate) fn parse(rule_set: &str, text: &str) -> Result<Self, Error> {
        let document = Document::parse(text).map_err(|source| Error::SchematronXml {
            rule_set: rule_set.to_owned(),
            source: Box::new(source),
        })?;
        let loader = Loader { rule_set };
        loader.schema(document.root_element())
    }
}

/// Carries the rule set name, so that every error can say where it happened.
struct Loader<'a> {
    rule_set: &'a str,
}

impl Loader<'_> {
    fn unsupported(&self, reason: impl Into<String>) -> Error {
        Error::UnsupportedSchematron {
            rule_set: self.rule_set.to_owned(),
            reason: reason.into(),
        }
    }

    fn attribute<'a>(&self, node: Node<'a, '_>, name: &str) -> Result<&'a str, Error> {
        node.attribute(name).ok_or_else(|| {
            self.unsupported(format!(
                "<{}> without `{name}` attribute",
                node.tag_name().name()
            ))
        })
    }

    fn schema(&self, root: Node<'_, '_>) -> Result<Schema, Error> {
        if !root.has_tag_name((SCHEMATRON, "schema")) {
            return Err(self.unsupported("the root element is not a Schematron <schema>"));
        }

        let mut schema = Schema::default();
        for child in root.children().filter(Node::is_element) {
            if child.has_tag_name((XSLT, "function")) {
                schema
                    .functions
                    .push(xslt::inline_function(child).map_err(|reason| self.unsupported(reason))?);
                continue;
            }
            if child.tag_name().namespace() != Some(SCHEMATRON) {
                return Err(
                    self.unsupported(format!("unknown element <{}>", child.tag_name().name()))
                );
            }
            match child.tag_name().name() {
                "ns" => schema.namespaces.push((
                    self.attribute(child, "prefix")?.to_owned(),
                    self.attribute(child, "uri")?.to_owned(),
                )),
                "let" => schema.lets.push(self.let_variable(child)?),
                "pattern" => schema.patterns.push(self.pattern(child)?),
                // Phases select a subset of the patterns. A validation here
                // always runs every pattern, like the official XSLT does.
                "title" | "p" | "phase" => {}
                other => return Err(self.unsupported(format!("unknown element <{other}>"))),
            }
        }
        Ok(schema)
    }

    fn let_variable(&self, node: Node<'_, '_>) -> Result<Let, Error> {
        Ok(Let {
            name: self.attribute(node, "name")?.to_owned(),
            value: self.attribute(node, "value")?.to_owned(),
        })
    }

    fn pattern(&self, node: Node<'_, '_>) -> Result<Pattern, Error> {
        if node.attribute("abstract") == Some("true") || node.has_attribute("is-a") {
            return Err(
                self.unsupported("abstract patterns; use the preprocessed form of the rule set")
            );
        }

        let mut pattern = Pattern::default();
        for child in node.children().filter(Node::is_element) {
            match child.tag_name().name() {
                "let" => pattern.lets.push(self.let_variable(child)?),
                "rule" => pattern.rules.push(self.rule(child)?),
                "title" | "p" => {}
                other => return Err(self.unsupported(format!("<{other}> inside <pattern>"))),
            }
        }
        Ok(pattern)
    }

    fn rule(&self, node: Node<'_, '_>) -> Result<Rule, Error> {
        if node.attribute("abstract") == Some("true") {
            return Err(
                self.unsupported("abstract rules; use the preprocessed form of the rule set")
            );
        }

        let mut rule = Rule {
            context: self.attribute(node, "context")?.to_owned(),
            lets: Vec::new(),
            checks: Vec::new(),
        };
        for child in node.children().filter(Node::is_element) {
            match child.tag_name().name() {
                "let" => rule.lets.push(self.let_variable(child)?),
                "assert" => rule.checks.push(self.check(child, CheckKind::Assert)?),
                "report" => rule.checks.push(self.check(child, CheckKind::Report)?),
                other => return Err(self.unsupported(format!("<{other}> inside <rule>"))),
            }
        }
        Ok(rule)
    }

    fn check(&self, node: Node<'_, '_>, kind: CheckKind) -> Result<Check, Error> {
        let severity = match node.attribute("flag") {
            // Schematron leaves the default open; the official XSLT treats a
            // check without flag as an error, so it is fatal here too.
            None | Some("fatal") => Severity::Fatal,
            Some("warning") => Severity::Warning,
            Some(other) => return Err(self.unsupported(format!("flag `{other}` on an assert"))),
        };

        // The message is plain text in the supported rule sets. Should a rule
        // set start to use <value-of> in messages, the placeholder text is
        // simply missing from the message; the check itself is unaffected.
        let message: String = node
            .descendants()
            .filter(Node::is_text)
            .filter_map(|text| text.text())
            .collect();

        Ok(Check {
            id: node.attribute("id").unwrap_or("(no id)").to_owned(),
            kind,
            severity,
            test: self.attribute(node, "test")?.to_owned(),
            message: message.split_whitespace().collect::<Vec<_>>().join(" "),
        })
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;

    const SCHEMA: &str = r#"
        <schema xmlns="http://purl.oclc.org/dsdl/schematron">
          <ns prefix="cbc" uri="urn:cbc"/>
          <let name="currency" value="/*/cbc:DocumentCurrencyCode"/>
          <pattern>
            <rule context="cbc:ID">
              <let name="length" value="string-length(.)"/>
              <assert id="R-1" flag="warning" test="$length &lt; 10">[R-1]-An identifier
                 should be short.</assert>
              <report id="R-2" test=". = ''">Empty.</report>
            </rule>
          </pattern>
        </schema>"#;

    fn first_rule() -> Rule {
        Schema::parse("test", SCHEMA)
            .unwrap()
            .patterns
            .remove(0)
            .rules
            .remove(0)
    }

    #[test]
    fn parse_reads_namespaces() {
        let schema = Schema::parse("test", SCHEMA).unwrap();

        assert_eq!(
            schema.namespaces,
            vec![("cbc".to_owned(), "urn:cbc".to_owned())]
        );
    }

    #[test]
    fn parse_reads_schema_level_variables() {
        let schema = Schema::parse("test", SCHEMA).unwrap();

        assert_eq!(schema.lets[0].name, "currency");
    }

    #[test]
    fn parse_unescapes_the_test_of_an_assert() {
        assert_eq!(first_rule().checks[0].test, "$length < 10");
    }

    #[test]
    fn parse_joins_a_wrapped_message_into_one_line() {
        assert_eq!(
            first_rule().checks[0].message,
            "[R-1]-An identifier should be short."
        );
    }

    #[test]
    fn parse_reads_the_flag_as_severity() {
        assert_eq!(first_rule().checks[0].severity, Severity::Warning);
    }

    #[test]
    fn parse_treats_a_check_without_flag_as_fatal() {
        assert_eq!(first_rule().checks[1].severity, Severity::Fatal);
    }

    #[test]
    fn parse_tells_reports_from_asserts() {
        assert_eq!(first_rule().checks[1].kind, CheckKind::Report);
    }

    #[test]
    fn parse_returns_error_when_a_pattern_is_abstract() {
        let text = r#"<schema xmlns="http://purl.oclc.org/dsdl/schematron"><pattern abstract="true"/></schema>"#;

        let error = Schema::parse("test", text).unwrap_err();

        assert_eq!(
            error.to_string(),
            "rule set `test` is not supported: abstract patterns; use the preprocessed form of the rule set"
        );
    }

    #[test]
    fn parse_returns_error_when_an_element_is_unknown() {
        let text = r#"<schema xmlns="http://purl.oclc.org/dsdl/schematron"><include href="x.sch"/></schema>"#;

        let error = Schema::parse("test", text).unwrap_err();

        assert_eq!(
            error.to_string(),
            "rule set `test` is not supported: unknown element <include>"
        );
    }

    #[test]
    fn parse_returns_error_when_the_file_is_not_xml() {
        let error = Schema::parse("test", "<schema").unwrap_err();

        assert!(
            matches!(error, Error::SchematronXml { .. }),
            "unexpected error: {error}"
        );
    }
}
