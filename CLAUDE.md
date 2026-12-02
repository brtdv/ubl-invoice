# ubl-invoice-rust

Rust port of the PHP library `num-num/ubl-invoice`. See `README.md` for the
layout, the `spec/` sources and the commands.

## Rules for this repository

- **Generated code.** `crates/ubl-invoice/src/cac`, `documents` and `codes`
  come from `cargo xtask codegen`. Change the generator in `xtask/src`, then
  regenerate. Never edit the output by hand.
- **Rust style.** Follow the `rust-best-practices` skill in
  `.agents/skills/`. In short: `thiserror` for errors, no `unwrap` or `expect`
  outside tests, `///` docs on every public item, `//` comments only for the
  why, test names that read as a sentence with one assertion each.
- **Lints.** `cargo clippy --workspace --all-targets` and `cargo fmt --all`
  have to be clean before work is done. Silence a lint only with
  `#[expect(..., reason = "...")]` (or `allow` in generated modules).
- **Dependencies of `ubl-invoice`.** Keep them minimal. Anything heavy, such
  as the XPath engine, belongs in `ubl-validator`, which `ubl-invoice` only
  uses as a dev-dependency.
- **`spec/` is the source of truth** and stays outside the crates, so it is
  not part of the published package. Do not modify upstream files; add a new
  version folder instead and move the `latest` link (`cargo xtask
  fetch-peppol <version>` does both for Peppol). Code and tests refer to
  `latest`, never to a version number.
- **Validator fidelity.** A change to `crates/ubl-validator` has to keep
  `tests/peppol_unit_tests.rs` passing and the results identical to Saxon
  (`saxon -xsl:spec/en16931/latest/xslt/EN16931-UBL-validation.xslt -s:<file>`).
- **XPath engine quirks.** `xee-xpath` evaluates both sides of `and`/`or`,
  slows down exponentially with nested parentheses, and fails on `name()` and
  on string functions without argument. `expression.rs` and
  `short_circuit.rs` rewrite the rules around that; read their module docs
  before touching either.
