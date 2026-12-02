//! `ubl-validate`: check UBL files against the EN 16931 and Peppol rules.
//!
//! ```text
//! ubl-validate [--rules peppol|en16931] [--release <dir>] [--warnings] <file>...
//! ```
//!
//! The exit code is 0 when every file is valid, 1 when the command was used
//! incorrectly or a file could not be processed, and 2 when a file breaks a
//! rule.

use std::path::PathBuf;
use std::process::ExitCode;

use ubl_validator::{Report, Validator};

const USAGE: &str = "\
Usage: ubl-validate [OPTIONS] <FILE>...

Validates UBL invoices and credit notes against business rules.

Options:
  -r, --rules <SET>    Rules to apply: `peppol` (EN 16931 plus Peppol BIS
                       Billing 3.0, the default) or `en16931`
      --release <DIR>  Use the Peppol release in DIR instead of the built-in
                       one, for example spec/peppol-bis-billing/3.0.18
  -w, --warnings       Also print findings that do not make a file invalid
  -h, --help           Print this help

Exit code: 0 when every file is valid, 1 on a usage error or an unreadable
file, 2 when a file breaks a rule.
";

/// Exit code for a file that breaks a rule, as opposed to a usage error.
const EXIT_INVALID: u8 = 2;

/// Which rules to apply.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Rules {
    /// The built-in Peppol release.
    Peppol,
    /// The built-in EN 16931 rules, without Peppol.
    En16931,
    /// A Peppol release in a folder on disk.
    Release(PathBuf),
}

/// The parsed command line.
#[derive(Debug, PartialEq, Eq)]
struct Options {
    rules: Rules,
    show_warnings: bool,
    files: Vec<String>,
}

/// What the command line asks for.
#[derive(Debug, PartialEq, Eq)]
enum Command {
    Validate(Options),
    Help,
}

fn parse_arguments(arguments: impl IntoIterator<Item = String>) -> Result<Command, String> {
    let mut options = Options {
        rules: Rules::Peppol,
        show_warnings: false,
        files: Vec::new(),
    };

    let mut arguments = arguments.into_iter();
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "-h" | "--help" => return Ok(Command::Help),
            "-w" | "--warnings" => options.show_warnings = true,
            "-r" | "--rules" => {
                options.rules = match arguments.next().as_deref() {
                    Some("peppol") => Rules::Peppol,
                    Some("en16931") => Rules::En16931,
                    Some(other) => return Err(format!("unknown rule set `{other}`")),
                    None => return Err("--rules needs a value".to_owned()),
                };
            }
            "--release" => {
                let directory = arguments.next().ok_or("--release needs a directory")?;
                options.rules = Rules::Release(PathBuf::from(directory));
            }
            option if option.starts_with('-') => return Err(format!("unknown option `{option}`")),
            _ => options.files.push(argument),
        }
    }

    if options.files.is_empty() {
        return Err("no file given".to_owned());
    }
    Ok(Command::Validate(options))
}

fn main() -> ExitCode {
    let options = match parse_arguments(std::env::args().skip(1)) {
        Ok(Command::Validate(options)) => options,
        Ok(Command::Help) => {
            print!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Err(reason) => {
            eprintln!("error: {reason}\n\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };

    let validator = match &options.rules {
        Rules::Peppol => Validator::peppol_bis_billing(),
        Rules::En16931 => Validator::en16931(),
        Rules::Release(directory) => Validator::peppol_release(directory),
    };
    let validator = match validator {
        Ok(validator) => validator,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::FAILURE;
        }
    };

    let mut exit_code = ExitCode::SUCCESS;
    for file in &options.files {
        let report = std::fs::read_to_string(file)
            .map_err(|error| error.to_string())
            .and_then(|xml| validator.validate(&xml).map_err(|error| error.to_string()));
        match report {
            Ok(report) => {
                print_report(file, &report, options.show_warnings);
                if !report.is_valid() {
                    exit_code = ExitCode::from(EXIT_INVALID);
                }
            }
            Err(reason) => {
                eprintln!("{file}: {reason}");
                // A broken rule in an earlier file stays the more specific outcome.
                if exit_code == ExitCode::SUCCESS {
                    exit_code = ExitCode::FAILURE;
                }
            }
        }
    }
    exit_code
}

fn print_report(file: &str, report: &Report, show_warnings: bool) {
    let fatals = report.fatals().count();
    let warnings = report.warnings().count();
    let verdict = if report.is_valid() {
        "valid"
    } else {
        "invalid"
    };
    println!("{file}: {verdict} ({fatals} fatal, {warnings} warnings)");

    for finding in report.fatals() {
        println!("  {finding}");
    }
    for error in &report.evaluation_errors {
        println!("  {error}");
    }
    if show_warnings {
        for finding in report.warnings() {
            println!("  {finding}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(arguments: &[&str]) -> Result<Command, String> {
        parse_arguments(arguments.iter().map(|argument| (*argument).to_owned()))
    }

    #[test]
    fn parse_arguments_defaults_to_the_peppol_rules() {
        let command = parse(&["invoice.xml"]).unwrap();

        assert_eq!(
            command,
            Command::Validate(Options {
                rules: Rules::Peppol,
                show_warnings: false,
                files: vec!["invoice.xml".to_owned()],
            })
        );
    }

    #[test]
    fn parse_arguments_reads_the_rule_set() {
        let Command::Validate(options) = parse(&["--rules", "en16931", "invoice.xml"]).unwrap()
        else {
            panic!("expected a validate command");
        };

        assert_eq!(options.rules, Rules::En16931);
    }

    #[test]
    fn parse_arguments_reads_a_release_directory() {
        let Command::Validate(options) = parse(&["--release", "spec/3.0.18", "a.xml"]).unwrap()
        else {
            panic!("expected a validate command");
        };

        assert_eq!(options.rules, Rules::Release(PathBuf::from("spec/3.0.18")));
    }

    #[test]
    fn parse_arguments_returns_error_when_the_release_has_no_directory() {
        assert_eq!(
            parse(&["--release"]),
            Err("--release needs a directory".to_owned())
        );
    }

    #[test]
    fn parse_arguments_reads_the_warnings_flag() {
        let Command::Validate(options) = parse(&["-w", "invoice.xml"]).unwrap() else {
            panic!("expected a validate command");
        };

        assert!(options.show_warnings);
    }

    #[test]
    fn parse_arguments_returns_help_when_asked() {
        assert_eq!(parse(&["--help"]), Ok(Command::Help));
    }

    #[test]
    fn parse_arguments_returns_error_when_no_file_is_given() {
        assert_eq!(parse(&["--warnings"]), Err("no file given".to_owned()));
    }

    #[test]
    fn parse_arguments_returns_error_when_the_rule_set_is_unknown() {
        assert_eq!(
            parse(&["--rules", "ubl", "a.xml"]),
            Err("unknown rule set `ubl`".to_owned())
        );
    }

    #[test]
    fn parse_arguments_returns_error_when_an_option_is_unknown() {
        assert_eq!(
            parse(&["--fast", "a.xml"]),
            Err("unknown option `--fast`".to_owned())
        );
    }
}
