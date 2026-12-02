//! Development tasks for this workspace.
//!
//! Run a task with `cargo xtask <task>`:
//!
//! - `codegen`: regenerate the UBL model in `crates/ubl-invoice` from the XSD
//!   files in `spec/xsd`, and the code list enums from the Peppol code lists
//!   in `spec/peppol-bis-billing`.
//! - `fetch-peppol <version>`: download a release of the Peppol BIS Billing
//!   rules, such as `3.0.22`, into `spec/peppol-bis-billing/<version>`, and
//!   point the `latest` link at it when it is the newest one present.

mod codes;
mod emit;
mod fetch;
mod names;
mod schema;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Directory of the UBL release the model is generated from.
const XSD_DIR: &str = "spec/xsd/os-UBL-2.1";
/// Directory of the Peppol code lists the `codes` module is generated from.
const CODELIST_DIR: &str = "spec/peppol-bis-billing/latest/structure/codelist";
/// Directory that holds one folder per release of the Peppol rules.
const PEPPOL_DIR: &str = "spec/peppol-bis-billing";
/// Source directory of the crate that receives the generated model.
const OUTPUT_DIR: &str = "crates/ubl-invoice/src";

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let result = match arguments.as_slice() {
        ["codegen"] => codegen(),
        ["fetch-peppol", version] => fetch_peppol(version),
        _ => Err(USAGE.into()),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

const USAGE: &str = "usage: cargo xtask <task>

tasks:
  codegen                 regenerate the model and the code lists from spec/
  fetch-peppol <version>  download a Peppol BIS Billing release into spec/";

type TaskResult = Result<(), Box<dyn std::error::Error>>;

fn fetch_peppol(version: &str) -> TaskResult {
    let spec_dir = workspace_root().join(PEPPOL_DIR);
    let target = fetch::fetch_peppol(version, &spec_dir)?;
    println!(
        "downloaded Peppol BIS Billing {version} into {}",
        target.display()
    );

    if fetch::promote_if_newer(version, &spec_dir)? {
        println!(
            "`latest` now points at {version}. Next: set `PEPPOL_BIS_BILLING_VERSION` in \
             crates/ubl-validator/src/lib.rs, then run `cargo xtask codegen` and \
             `cargo test --workspace`."
        );
    } else {
        println!(
            "`latest` is unchanged. Test this release with \
             `PEPPOL_RELEASE={version} cargo test -p ubl-validator --test peppol_unit_tests`."
        );
    }
    Ok(())
}

fn codegen() -> TaskResult {
    let root = workspace_root();
    let schema = schema::Schema::load(&root.join(XSD_DIR))?;
    let mut files = emit::write_model(&schema, &root.join(OUTPUT_DIR))?;
    files.extend(codes::write_codes(
        &root.join(CODELIST_DIR),
        &root.join(OUTPUT_DIR),
    )?);
    format_files(&files)?;

    println!(
        "generated {} aggregate types and {} document types",
        schema.aggregates.len(),
        schema.documents.len()
    );
    Ok(())
}

/// The generated code is committed, so it goes through rustfmt like the rest.
fn format_files(files: &[PathBuf]) -> TaskResult {
    // One rustfmt call per chunk keeps the command line below the OS limit.
    for chunk in files.chunks(100) {
        let status = std::process::Command::new("rustfmt")
            .args(["--edition", "2024"])
            .args(chunk)
            .status()?;
        if !status.success() {
            return Err("rustfmt failed on the generated code".into());
        }
    }
    Ok(())
}

fn workspace_root() -> PathBuf {
    // `CARGO_MANIFEST_DIR` is the `xtask` directory, one level below the root.
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}
