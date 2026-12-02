# Changelog

All notable changes to the crates in this repository are listed here. The
format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and
the versions follow [Semantic Versioning](https://semver.org/).

## ubl-invoice

### 0.1.1 (2026-12-02)

#### Added

- `BinaryObject::from_bytes` and `BinaryObject::to_bytes`, to embed a file
  and to get an attachment back out without handling Base64 yourself.
- `Error::InvalidBase64`.
- Four runnable examples: `peppol_invoice`, `credit_note`,
  `invoice_with_attachment` and `read_invoice`.
- A README written for the crate page, with a compile-checked example.

### 0.1.0 (2026-12-02)

First release.

#### Added

- The data model of all 65 UBL 2.1 document types and 228 aggregates,
  generated from the official XSD files.
- Reading and writing XML through the `Document` trait.
- Value types for UBL leaf elements: `Amount`, `Quantity`, `Measure`,
  `Numeric`, `Code`, `Identifier`, `Text`, `BinaryObject`, `Date`, `Time`.
- 17 code lists as enums, generated from the code lists of Peppol BIS Billing
  3.0.22.
- UBL extensions with raw XML content.

## ubl-validator

Not published yet.

### 0.1.0 (unreleased)

#### Added

- Validation against EN 16931 (1.3.17) and Peppol BIS Billing (3.0.22) by
  running the official Schematron files on an XPath engine written in Rust.
- Loading a rule set from any self-contained Schematron file, and a Peppol
  release from a folder on disk.
- The `ubl-validate` command.
