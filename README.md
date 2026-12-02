# ubl-invoice (Rust)

[![crates.io](https://img.shields.io/crates/v/ubl-invoice.svg)](https://crates.io/crates/ubl-invoice)
[![docs.rs](https://img.shields.io/docsrs/ubl-invoice)](https://docs.rs/ubl-invoice)
[![CI](https://github.com/brtdv/ubl-invoice/actions/workflows/ci.yml/badge.svg)](https://github.com/brtdv/ubl-invoice/actions/workflows/ci.yml)

Create, read and validate UBL 2.1 documents in Rust, such as EN 16931 and
Peppol BIS Billing invoices and credit notes. A more complete Rust port of the
PHP library I started at
[`num-num/ubl-invoice`](https://github.com/num-num/ubl-invoice).

## Crates

| Crate | What it does | Dependencies |
|---|---|---|
| `crates/ubl-invoice` | The data model of all 65 UBL 2.1 document types, with XML reading and writing and typed code lists | `quick-xml`, `rust_decimal`, `chrono`, `thiserror` |
| `crates/ubl-validator` | Checks a document against the EN 16931 and Peppol BIS Billing rules, without Java. Library plus the `ubl-validate` command | `xee-xpath` (large); meant as a dev-dependency |
| `xtask` | Generates the model and the code lists from the files in `spec/`. Not published | |

## Writing an invoice

```rust
use ubl_invoice::cac::{CustomerParty, InvoiceLine, Item, MonetaryTotal, SupplierParty};
use ubl_invoice::documents::Invoice;
use ubl_invoice::types::Amount;
use ubl_invoice::{Decimal, Document};

let amount = Amount::new("100.00".parse::<Decimal>()?, "EUR");
let line = InvoiceLine::new("1", amount.clone(), Item::new().with_name("Consulting"));
let invoice = Invoice::new(
    "INV-2026-001",
    chrono::NaiveDate::from_ymd_opt(2026, 3, 9).unwrap(),
    SupplierParty::new(),
    CustomerParty::new(),
    MonetaryTotal::new(amount),
    vec![line],
);

let xml = invoice.to_xml();
let same_invoice = Invoice::from_xml(&xml)?;
```

`new` takes the elements the UBL schema marks as mandatory, so a document that
misses one does not compile. Every other element has a chainable `with_*`
method. A complete Peppol invoice is in
[`crates/ubl-invoice/tests/peppol_rules.rs`](crates/ubl-invoice/tests/peppol_rules.rs).

## Validating

```rust
let report = ubl_validator::Validator::peppol_bis_billing()?.validate(&xml)?;
for finding in report.fatals() {
    println!("{finding}");
}
```

Or from the command line, with the `ubl-validate` command:

```sh
cargo install --path crates/ubl-validator        # once, puts ubl-validate on your PATH

ubl-validate invoice.xml                         # EN 16931 plus Peppol BIS Billing
ubl-validate --warnings invoice.xml creditnote.xml
ubl-validate --rules en16931 invoice.xml         # EN 16931 only
ubl-validate --release spec/peppol-bis-billing/3.0.18 invoice.xml
```

Without installing, `cargo run --release -p ubl-validator -- <arguments>` does
the same. The exit code is 0 when every file is valid, 1 on a usage error or
an unreadable file, and 2 when a file breaks a rule.

The validator runs the official Schematron files on an XPath engine written in
Rust. It gives the same result as Saxon on the EN 16931 example documents and
passes the unit test suite that Peppol publishes with its rules (154 files).

## The `spec/` folder

`spec/` holds the official files everything is derived from. It sits outside
the crates, so it is in this repository but not in the package a user of
`ubl-invoice` downloads.

| Folder | Content | Upstream | Licence |
|---|---|---|---|
| `spec/xsd/os-UBL-2.1` | UBL 2.1 schemas | <https://docs.oasis-open.org/ubl/> | OASIS, free to redistribute with the notice in the files |
| `spec/en16931/<version>` | EN 16931 Schematron, XSLT and examples | Releases of <https://github.com/ConnectingEurope/eInvoicing-EN16931> (`en16931-ubl-<version>.zip`) | EUPL 1.2 |
| `spec/peppol-bis-billing/<version>` | Peppol BIS Billing rules (with Peppol's own copy of the EN 16931 rules), unit tests and code lists | Tags of <https://github.com/OpenPEPPOL/peppol-bis-invoice-3> | Not stated in the repository |

Each of the two rule folders has a `latest` link that points at the version
in use. The validator, the code list generator and the tests all read through
that link, so nothing else names a version.

Peppol releases twice a year (May and November), EN 16931 a few weeks before.
The current Peppol release is listed on
<https://docs.peppol.eu/poacc/billing/3.0/release-notes/>.

### Moving to a new Peppol release

```sh
cargo xtask fetch-peppol 3.0.23
```

This downloads the release into `spec/peppol-bis-billing/3.0.23` and, because
it is newer, points `latest` at it. Then set `PEPPOL_BIS_BILLING_VERSION` in
`crates/ubl-validator/src/lib.rs` (a test fails until it matches the link),
run `cargo xtask codegen` for the code lists and `cargo test --workspace`,
and commit the new folder together with the link.

### Trying another Peppol release

A release that is older than `latest` is downloaded next to it and leaves the
link alone:

```sh
cargo xtask fetch-peppol 3.0.18

# Run that release's own unit tests against its own rules
PEPPOL_RELEASE=3.0.18 cargo test -p ubl-validator --test peppol_unit_tests

# Validate a document against it
cargo run --release -p ubl-validator -- --release spec/peppol-bis-billing/3.0.18 invoice.xml
```

In code, `Validator::peppol_release(path)` does the same.

### Moving to a new EN 16931 release

Unpack `en16931-ubl-<version>.zip` into `spec/en16931/<version>`, point
`spec/en16931/latest` at it and set `EN16931_VERSION` in
`crates/ubl-validator/src/lib.rs`. Only `Validator::en16931()` uses these
files; `Validator::peppol_bis_billing()` uses the copy inside the Peppol
release, as a Peppol access point does.

### Why UBL 2.1

The model is generated from UBL 2.1 on purpose: EN 16931 and Peppol BIS
Billing are bound to that version. Newer versions only add to it. A schema
comparison with UBL 2.5 (August 2026) shows no removed type, no reordered
element and no new mandatory element, so the generator can move to a newer
release later without breaking documents written today.

## Development

Common tasks, all run from the repository root:

| Task | Command |
|---|---|
| Run every test | `cargo test --workspace` |
| Run the tests of one crate | `cargo test -p ubl-invoice` |
| Run one test file | `cargo test -p ubl-invoice --test peppol_rules` |
| Run the Peppol unit test suite | `cargo test -p ubl-validator --test peppol_unit_tests` |
| The same for another release | `PEPPOL_RELEASE=3.0.18 cargo test -p ubl-validator --test peppol_unit_tests` |
| Lint (has to stay free of warnings) | `cargo clippy --workspace --all-targets` |
| Format | `cargo fmt --all` |
| Build and open the API docs | `cargo doc --workspace --no-deps --open` |
| Regenerate `cac/`, `documents/` and `codes/` | `cargo xtask codegen` |
| Download a Peppol BIS Billing release | `cargo xtask fetch-peppol <version>` |
| Validate a file | `cargo run --release -p ubl-validator -- invoice.xml` |
| See what the published package contains | `cargo package --list -p ubl-invoice` |

The XSD checks in the tests call `xmllint`; without it they are skipped with a
note. Comparing the validator with the reference implementation needs
[Saxon](https://www.saxonica.com) (`brew install saxon`):

```sh
saxon -xsl:spec/en16931/latest/xslt/EN16931-UBL-validation.xslt -s:invoice.xml
```

`crates/ubl-invoice/src/{cac,documents,codes}` are generated. Change the
generator in `xtask/`, never the output.

## Licence

The code in this repository is released under the [MIT licence](LICENSE).

The files in `spec/` are not ours and keep the licence of their publisher, as
listed in the table above. `ubl-validator` embeds the EN 16931 and Peppol rule
files at build time, so a binary built from it carries those rules along.
