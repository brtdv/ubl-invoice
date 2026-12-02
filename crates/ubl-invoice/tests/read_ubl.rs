//! Reads sample invoices and credit notes from disk. Ported from `Read/ReadUbl.php`.
//!
//! `Reader::ubl()` of the PHP library detects the document type from the root
//! element. In Rust the caller names the type by choosing `Invoice` or
//! `CreditNote`, and `read_fixtures.rs` covers the wrong-root error.

mod common;

use common::fixture;
use ubl_invoice::Document;
use ubl_invoice::documents::{CreditNote, Invoice};

#[test]
fn invoice_reads_the_ubl_2_1_example() {
    let result = Invoice::from_xml(&fixture("UBL-Invoice-2.1-Example.xml"));

    assert!(result.is_ok(), "reading failed: {}", result.unwrap_err());
}

#[test]
fn invoice_reads_the_ubl_2_0_detached_example() {
    let result = Invoice::from_xml(&fixture("UBL-Invoice-2.0-Detached.xml"));

    assert!(result.is_ok(), "reading failed: {}", result.unwrap_err());
}

#[test]
fn invoice_reads_the_simple_example() {
    let result = Invoice::from_xml(&fixture("ubl-invoice-simple.xml"));

    assert!(result.is_ok(), "reading failed: {}", result.unwrap_err());
}

#[test]
fn credit_note_reads_the_example() {
    let result = CreditNote::from_xml(&fixture("UBL-CreditNote.xml"));

    assert!(result.is_ok(), "reading failed: {}", result.unwrap_err());
}
