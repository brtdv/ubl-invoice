//! Runs the unit test suite that Peppol publishes with its rules.
//!
//! Each file in `spec/peppol-bis-billing/<version>/rules/unit-UBL-*` holds
//! small documents together with the rules they have to pass or break. The
//! suite is the specification of the rules by example, so passing it means
//! this crate applies the rules the way Peppol intends.

use std::path::{Path, PathBuf};

use roxmltree::{Document, Node};
use ubl_validator::{Report, Severity, Validator};

const SUITE: &str = "http://difi.no/xsd/vefa/validator/1.0";

/// What a test document is expected to do with one rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Expectation {
    Success,
    Error,
    Warning,
}

/// Environment variable that selects the release to test, as a folder name
/// below `spec/peppol-bis-billing`. Defaults to `latest`.
///
/// ```text
/// cargo xtask fetch-peppol 3.0.18
/// PEPPOL_RELEASE=3.0.18 cargo test -p ubl-validator --test peppol_unit_tests
/// ```
const RELEASE_VARIABLE: &str = "PEPPOL_RELEASE";

fn release_directory() -> PathBuf {
    let release = std::env::var(RELEASE_VARIABLE).unwrap_or_else(|_| "latest".to_owned());
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../spec/peppol-bis-billing")
        .join(release)
}

fn rules_directory() -> PathBuf {
    release_directory().join("rules")
}

/// The test files of every `unit-UBL-*` folder, in a stable order.
fn test_files() -> Vec<PathBuf> {
    let mut files = Vec::new();
    let Ok(folders) = std::fs::read_dir(rules_directory()) else {
        return files;
    };
    for folder in folders.flatten().map(|entry| entry.path()) {
        let is_suite = folder
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with("unit-UBL-"));
        if !is_suite {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        files.extend(
            entries
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| path.is_file()),
        );
    }
    files.sort();
    files
}

fn expectations(test: Node<'_, '_>) -> Vec<(Expectation, String)> {
    test.children()
        .filter(|child| child.has_tag_name((SUITE, "assert")))
        .flat_map(|assert| assert.children().filter(Node::is_element))
        .filter_map(|expected| {
            let expectation = match expected.tag_name().name() {
                "success" => Expectation::Success,
                "error" => Expectation::Error,
                "warning" => Expectation::Warning,
                _ => return None,
            };
            Some((expectation, expected.text()?.trim().to_owned()))
        })
        .collect()
}

fn check(report: &Report, expectation: Expectation, rule_id: &str) -> Result<(), String> {
    let severities: Vec<Severity> = report
        .findings
        .iter()
        .filter(|finding| finding.rule_id == rule_id)
        .map(|finding| finding.severity)
        .collect();
    let met = match expectation {
        Expectation::Success => severities.is_empty(),
        Expectation::Error => severities.contains(&Severity::Fatal),
        Expectation::Warning => severities.contains(&Severity::Warning),
    };
    if met {
        Ok(())
    } else {
        Err(format!(
            "expected {expectation:?} for {rule_id}, the report holds {severities:?}"
        ))
    }
}

/// Runs every test of one file and returns a description of each mismatch.
fn run_file(validator: &Validator, path: &Path) -> Vec<String> {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => return vec![format!("{name}: {error}")],
    };
    let suite = match Document::parse(&text) {
        Ok(suite) => suite,
        Err(error) => return vec![format!("{name}: {error}")],
    };

    let mut mismatches = Vec::new();
    let tests = suite
        .root_element()
        .children()
        .filter(|child| child.has_tag_name((SUITE, "test")));
    for (index, test) in tests.enumerate() {
        // The document under test is the one child that is not part of the
        // test suite vocabulary. It declares its own namespaces, so its
        // source text is a complete document.
        let Some(document) = test
            .children()
            .find(|child| child.is_element() && child.tag_name().namespace() != Some(SUITE))
        else {
            continue;
        };
        let report = match validator.validate(&text[document.range()]) {
            Ok(report) => report,
            Err(error) => {
                mismatches.push(format!("{name} test {}: {error}", index + 1));
                continue;
            }
        };
        for (expectation, rule_id) in expectations(test) {
            if let Err(reason) = check(&report, expectation, &rule_id) {
                mismatches.push(format!("{name} test {}: {reason}", index + 1));
            }
        }
        // A rule that could not be evaluated only matters when the test is
        // about that rule; unrelated rules trip over these minimal documents.
        for error in &report.evaluation_errors {
            if expectations(test)
                .iter()
                .any(|(_, rule_id)| *rule_id == error.rule_id)
            {
                mismatches.push(format!("{name} test {}: {error}", index + 1));
            }
        }
    }
    mismatches
}

#[test]
fn validator_agrees_with_the_peppol_unit_test_suite() {
    let files = test_files();
    if files.is_empty() {
        // The suite lives in `spec/`, which is not part of a packaged crate.
        eprintln!(
            "skipped: {} holds no test suite",
            rules_directory().display()
        );
        return;
    }
    // The rules are read from the same release as the tests, so that an older
    // release is checked against its own expectations.
    let validator = Validator::peppol_release(&release_directory())
        .expect("the rule sets of the release compile");

    let mismatches: Vec<String> = files
        .iter()
        .flat_map(|path| run_file(&validator, path))
        .collect();

    assert!(
        mismatches.is_empty(),
        "{} mismatches in {} files:\n{}",
        mismatches.len(),
        files.len(),
        mismatches.join("\n")
    );
}
