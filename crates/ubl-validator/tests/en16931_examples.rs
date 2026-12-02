//! Validates the example documents that ship with the EN 16931 rules.
//!
//! The expected rule identifiers below were produced by running the official
//! XSLT of the same release through Saxon, the reference implementation. A
//! difference means this crate and the reference disagree on a rule.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use ubl_validator::Validator;

fn examples_directory() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spec/en16931/latest/examples")
}

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../ubl-invoice/tests/fixtures")
        .join(name)
}

/// The identifiers of the rules a file breaks, or `None` when the file is
/// absent (the examples are not part of a packaged crate).
fn broken_rules(validator: &Validator, path: &Path) -> Option<BTreeSet<String>> {
    let xml = std::fs::read_to_string(path).ok()?;
    let report = validator
        .validate(&xml)
        .expect("the example is well-formed");
    assert!(
        report.evaluation_errors.is_empty(),
        "rules could not be evaluated on {}: {:?}",
        path.display(),
        report.evaluation_errors
    );
    Some(
        report
            .findings
            .into_iter()
            .map(|finding| finding.rule_id)
            .collect(),
    )
}

#[test]
fn every_official_example_passes_the_rules() {
    let Ok(entries) = std::fs::read_dir(examples_directory()) else {
        eprintln!("skipped: {} does not exist", examples_directory().display());
        return;
    };
    let validator = Validator::en16931().expect("the embedded rule set compiles");

    let invalid: Vec<String> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter_map(|path| {
            let broken = broken_rules(&validator, &path)?;
            (!broken.is_empty()).then(|| format!("{}: {broken:?}", path.display()))
        })
        .collect();

    assert!(
        invalid.is_empty(),
        "examples that break rules:\n{}",
        invalid.join("\n")
    );
}

#[test]
fn credit_note_sample_breaks_the_same_rules_as_with_saxon() {
    let validator = Validator::en16931().expect("the embedded rule set compiles");

    let Some(broken) = broken_rules(&validator, &fixture("UBL-CreditNote.xml")) else {
        return;
    };

    let expected: BTreeSet<String> = ["UBL-CR-672", "UBL-CR-678"]
        .iter()
        .map(|id| (*id).to_owned())
        .collect();
    assert_eq!(broken, expected);
}

#[test]
fn document_with_a_repeated_default_namespace_is_validated() {
    // The OASIS example declares the `cac` namespace a second time as default
    // namespace on nested elements, which the XPath engine cannot handle in
    // `name()`. Saxon reports 53 broken rules for this file.
    let validator = Validator::en16931().expect("the embedded rule set compiles");

    let Some(broken) = broken_rules(&validator, &fixture("UBL-Invoice-2.1-Example.xml")) else {
        return;
    };

    assert_eq!(broken.len(), 53);
}
