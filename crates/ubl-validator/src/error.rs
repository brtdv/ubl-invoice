//! The error type of the validator.

/// Everything that can stop a validation from producing a [`Report`](crate::Report).
///
/// A document that breaks business rules is not an error: it yields a report
/// with findings. An error means the rules or the document could not be
/// processed at all.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// A Schematron file could not be read from disk.
    #[error("rule file {} could not be read: {source}", path.display())]
    RuleFile {
        /// The file that was being read.
        path: std::path::PathBuf,
        /// The underlying I/O error.
        #[source]
        source: std::io::Error,
    },

    /// A Schematron file is not well-formed XML.
    #[error("rule set `{rule_set}` is not well-formed XML: {source}")]
    SchematronXml {
        /// Name of the rule set that was being loaded.
        rule_set: String,
        /// The parser error.
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },

    /// A Schematron file uses a construct this crate does not implement.
    ///
    /// The loader fails on anything it does not understand instead of
    /// skipping it, because a silently skipped rule would make an invalid
    /// document look valid.
    #[error("rule set `{rule_set}` is not supported: {reason}")]
    UnsupportedSchematron {
        /// Name of the rule set that was being loaded.
        rule_set: String,
        /// What was found and where.
        reason: String,
    },

    /// An XPath expression of a rule set does not compile.
    #[error("rule set `{rule_set}`, {location}: the expression does not compile: {reason}")]
    Expression {
        /// Name of the rule set the expression belongs to.
        rule_set: String,
        /// The rule or assert that holds the expression.
        location: String,
        /// The compiler message.
        reason: String,
    },

    /// The document to validate is not well-formed XML.
    #[error("the document is not well-formed XML: {0}")]
    Document(String),
}
