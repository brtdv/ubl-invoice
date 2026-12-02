//! Prints the identifiers of the rules a document breaks, one line per file.
//!
//! Used to compare this crate with a reference validator:
//!
//! ```text
//! cargo run -p ubl-validator --example failed_rules -- en16931 invoice.xml
//! ```

use std::collections::BTreeSet;
use std::process::ExitCode;

use ubl_validator::{RuleSet, Validator};

fn main() -> ExitCode {
    let mut arguments = std::env::args().skip(1);
    let rule_set = match arguments.next().as_deref() {
        Some("en16931") => RuleSet::en16931(),
        Some("peppol") => RuleSet::peppol_bis_billing(),
        _ => {
            eprintln!("usage: failed_rules <en16931|peppol> <file>...");
            return ExitCode::FAILURE;
        }
    };
    let validator = match rule_set.and_then(|rule_set| Validator::new([rule_set])) {
        Ok(validator) => validator,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::FAILURE;
        }
    };

    for path in arguments {
        let report = std::fs::read_to_string(&path)
            .map_err(|error| error.to_string())
            .and_then(|xml| validator.validate(&xml).map_err(|error| error.to_string()));
        match report {
            Ok(report) => {
                let failed: BTreeSet<&str> = report
                    .findings
                    .iter()
                    .map(|finding| finding.rule_id.as_str())
                    .collect();
                let failed: Vec<&str> = failed.into_iter().collect();
                println!(
                    "{path}\tfailed={}\terrors={}",
                    failed.join(" "),
                    report.evaluation_errors.len()
                );
                for error in &report.evaluation_errors {
                    eprintln!("{path}: {error}");
                }
            }
            Err(error) => println!("{path}\terror={error}"),
        }
    }
    ExitCode::SUCCESS
}
