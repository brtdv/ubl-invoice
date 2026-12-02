//! Reads real-world sample documents and writes them back.

mod common;

use common::{assert_schema_valid, fixture};
use pretty_assertions::assert_eq;
use ubl_invoice::documents::{CreditNote, Invoice};
use ubl_invoice::{Document, Error};

#[test]
fn invoice_reads_the_oasis_ubl_2_1_example() {
    let invoice = Invoice::from_xml(&fixture("UBL-Invoice-2.1-Example.xml")).unwrap();

    assert_eq!(invoice.id.value, "TOSL108");
}

#[test]
fn invoice_reads_every_line_of_the_oasis_example() {
    let invoice = Invoice::from_xml(&fixture("UBL-Invoice-2.1-Example.xml")).unwrap();

    assert_eq!(invoice.invoice_line.len(), 5);
}

#[test]
fn invoice_reads_the_simple_sample() {
    let result = Invoice::from_xml(&fixture("ubl-invoice-simple.xml"));

    assert!(result.is_ok(), "reading failed: {}", result.unwrap_err());
}

#[test]
fn invoice_reads_the_ubl_2_0_sample() {
    let result = Invoice::from_xml(&fixture("UBL-Invoice-2.0-Detached.xml"));

    assert!(result.is_ok(), "reading failed: {}", result.unwrap_err());
}

#[test]
fn credit_note_reads_the_sample() {
    let result = CreditNote::from_xml(&fixture("UBL-CreditNote.xml"));

    assert!(result.is_ok(), "reading failed: {}", result.unwrap_err());
}

#[test]
fn invoice_returns_error_when_document_is_a_credit_note() {
    let error = Invoice::from_xml(&fixture("UBL-CreditNote.xml")).unwrap_err();

    assert!(
        matches!(
            error,
            Error::UnexpectedRoot {
                expected: "Invoice",
                ..
            }
        ),
        "unexpected error: {error}"
    );
}

#[test]
fn invoice_is_unchanged_after_a_round_trip() {
    let invoice = Invoice::from_xml(&fixture("UBL-Invoice-2.1-Example.xml")).unwrap();

    let reread = Invoice::from_xml(&invoice.to_xml()).unwrap();

    assert_eq!(reread, invoice);
}

#[test]
fn invoice_written_from_the_oasis_example_is_schema_valid() {
    let invoice = Invoice::from_xml(&fixture("UBL-Invoice-2.1-Example.xml")).unwrap();

    assert_schema_valid(&invoice.to_xml(), "Invoice");
}

#[test]
fn credit_note_written_from_the_sample_is_schema_valid() {
    let credit_note = CreditNote::from_xml(&fixture("UBL-CreditNote.xml")).unwrap();

    assert_schema_valid(&credit_note.to_xml(), "CreditNote");
}
