//! Validate UBL invoices and credit notes against business rules, in pure Rust.
//!
//! The rules for European e-invoices are published as
//! [Schematron](https://schematron.com) files: one set for the standard
//! EN 16931 and one that Peppol adds on top for BIS Billing 3.0. The official
//! way to apply them needs an XSLT 2.0 processor, which in practice means
//! Java. This crate runs the same Schematron files on an XPath engine written
//! in Rust instead, so a test suite can validate what it generates without
//! leaving `cargo test`.
//!
//! ```
//! use ubl_validator::Validator;
//!
//! let validator = Validator::peppol_bis_billing()?;
//! let report = validator.validate("<Invoice xmlns='urn:oasis:names:specification:ubl:schema:xsd:Invoice-2'/>")?;
//!
//! for finding in report.fatals() {
//!     println!("{finding}");
//! }
//! assert!(!report.is_valid());
//! # Ok::<(), ubl_validator::Error>(())
//! ```
//!
//! The crate is meant as a development dependency. The XPath engine pulls in
//! a large dependency tree, which is fine for tests and tools and unwanted in
//! the library that builds the documents.

mod error;
mod expression;
mod report;
mod schematron;
mod short_circuit;
mod validator;
mod xslt;

pub use error::Error;
pub use report::{EvaluationError, Finding, Report, Severity};
pub use validator::Validator;

use std::path::Path;

use schematron::Schema;

/// The EN 16931 rules for UBL as CEN publishes them, in their preprocessed
/// (include-free) form.
const EN16931_SCHEMATRON: &str = include_str!(
    "../../../spec/en16931/latest/schematron/preprocessed/EN16931-UBL-validation-preprocessed.sch"
);
/// The copy of the EN 16931 rules that ships inside a Peppol release.
const PEPPOL_EN16931_SCHEMATRON: &str =
    include_str!("../../../spec/peppol-bis-billing/latest/rules/sch/CEN-EN16931-UBL.sch");
/// The Peppol BIS Billing 3.0 rules for UBL.
const PEPPOL_SCHEMATRON: &str =
    include_str!("../../../spec/peppol-bis-billing/latest/rules/sch/PEPPOL-EN16931-UBL.sch");

/// Where the two rule files sit inside a Peppol release folder.
const RELEASE_EN16931_FILE: &str = "rules/sch/CEN-EN16931-UBL.sch";
const RELEASE_PEPPOL_FILE: &str = "rules/sch/PEPPOL-EN16931-UBL.sch";

/// A set of business rules, loaded from a Schematron file.
///
/// ```
/// use ubl_validator::RuleSet;
///
/// let rules = RuleSet::from_schematron(
///     "house rules",
///     r#"<schema xmlns="http://purl.oclc.org/dsdl/schematron">
///          <pattern>
///            <rule context="/*">
///              <assert id="HOUSE-1" test="@version">A document states its version.</assert>
///            </rule>
///          </pattern>
///        </schema>"#,
/// )?;
///
/// assert_eq!(rules.name(), "house rules");
/// # Ok::<(), ubl_validator::Error>(())
/// ```
#[derive(Debug, Clone)]
pub struct RuleSet {
    name: String,
    schema: Schema,
}

impl RuleSet {
    /// Version of the EN 16931 validation artefacts this crate embeds, the
    /// one `spec/en16931/latest` points at.
    pub const EN16931_VERSION: &'static str = "1.3.17";
    /// Version of the Peppol BIS Billing release this crate embeds, the one
    /// `spec/peppol-bis-billing/latest` points at.
    pub const PEPPOL_BIS_BILLING_VERSION: &'static str = "3.0.22";

    /// Loads a rule set from the text of a Schematron file.
    ///
    /// The file has to be self-contained: no `<include>` and no abstract
    /// patterns. Rule sets that use those ship a preprocessed variant.
    ///
    /// # Errors
    ///
    /// - [`Error::SchematronXml`] when `schematron` is not well-formed XML.
    /// - [`Error::UnsupportedSchematron`] when it uses a Schematron construct
    ///   this crate does not implement.
    pub fn from_schematron(name: impl Into<String>, schematron: &str) -> Result<Self, Error> {
        let name = name.into();
        let schema = Schema::parse(&name, schematron)?;
        Ok(Self { name, schema })
    }

    /// Loads a rule set from a Schematron file on disk.
    ///
    /// # Errors
    ///
    /// [`Error::RuleFile`] when the file cannot be read, and otherwise the
    /// errors of [`RuleSet::from_schematron`].
    pub fn from_schematron_file(name: impl Into<String>, path: &Path) -> Result<Self, Error> {
        let schematron = std::fs::read_to_string(path).map_err(|source| Error::RuleFile {
            path: path.to_owned(),
            source,
        })?;
        Self::from_schematron(name, &schematron)
    }

    /// The EN 16931 rules for UBL invoices and credit notes, as published by
    /// CEN.
    ///
    /// # Errors
    ///
    /// See [`RuleSet::from_schematron`]. The embedded file is covered by the
    /// tests of this crate, so an error here points at a broken build.
    pub fn en16931() -> Result<Self, Error> {
        Self::from_schematron(
            format!("EN 16931 {}", Self::EN16931_VERSION),
            EN16931_SCHEMATRON,
        )
    }

    /// The EN 16931 rules as bundled with the embedded Peppol release.
    ///
    /// Peppol ships its own copy of the EN 16931 rules, which trails the CEN
    /// release by a version or more. An access point validates with that
    /// copy, so this is the one to combine with
    /// [`RuleSet::peppol_bis_billing`].
    ///
    /// # Errors
    ///
    /// See [`RuleSet::en16931`].
    pub fn peppol_en16931() -> Result<Self, Error> {
        Self::from_schematron(
            format!("EN 16931 (Peppol {})", Self::PEPPOL_BIS_BILLING_VERSION),
            PEPPOL_EN16931_SCHEMATRON,
        )
    }

    /// The rules Peppol BIS Billing 3.0 adds on top of EN 16931.
    ///
    /// # Errors
    ///
    /// See [`RuleSet::en16931`].
    pub fn peppol_bis_billing() -> Result<Self, Error> {
        Self::from_schematron(
            format!("Peppol BIS Billing {}", Self::PEPPOL_BIS_BILLING_VERSION),
            PEPPOL_SCHEMATRON,
        )
    }

    /// The two rule sets of a Peppol release on disk: its copy of EN 16931
    /// and the Peppol rules.
    ///
    /// `release` is a folder as `cargo xtask fetch-peppol <version>` creates
    /// it, such as `spec/peppol-bis-billing/3.0.18`. This is how to validate
    /// against a release other than the embedded one.
    ///
    /// # Errors
    ///
    /// See [`RuleSet::from_schematron_file`].
    pub fn peppol_release(release: &Path) -> Result<[Self; 2], Error> {
        // The folder is named after the version, which makes it the best
        // label for the findings these rules produce.
        let version = release.file_name().map_or_else(
            || release.display().to_string(),
            |name| name.to_string_lossy().into_owned(),
        );
        Ok([
            Self::from_schematron_file(
                format!("EN 16931 (Peppol {version})"),
                &release.join(RELEASE_EN16931_FILE),
            )?,
            Self::from_schematron_file(
                format!("Peppol BIS Billing {version}"),
                &release.join(RELEASE_PEPPOL_FILE),
            )?,
        ])
    }

    /// The name given to the rule set, as it appears in findings.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::RuleSet;

    /// The version a `latest` link in `spec/` points at, or `None` when the
    /// folder is absent, as it is in a packaged crate.
    fn latest(folder: &str) -> Option<String> {
        let link = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../spec")
            .join(folder)
            .join("latest");
        let target = std::fs::read_link(link).ok()?;
        Some(target.to_string_lossy().into_owned())
    }

    #[test]
    fn peppol_version_constant_matches_the_latest_link() {
        if let Some(version) = latest("peppol-bis-billing") {
            assert_eq!(RuleSet::PEPPOL_BIS_BILLING_VERSION, version);
        }
    }

    #[test]
    fn en16931_version_constant_matches_the_latest_link() {
        if let Some(version) = latest("en16931") {
            assert_eq!(RuleSet::EN16931_VERSION, version);
        }
    }
}
