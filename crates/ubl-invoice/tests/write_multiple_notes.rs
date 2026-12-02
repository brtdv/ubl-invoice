//! Writes several notes on an invoice. Ported from `Write/MultipleNotesTest.php`.
//!
//! The PHP test also sets a party identification scheme name on the supplier;
//! that is covered by `write_party_identification_scheme_name.rs`.
//! Only the UBL 2.1 schemas are available, so the PHP validation against 2.2 runs against 2.1.

mod common;

use common::{assert_schema_valid, date, simple_invoice};
use ubl_invoice::Document;
use ubl_invoice::cac::{DocumentReference, Period};
use ubl_invoice::documents::Invoice;

fn invoice_with_three_notes() -> Invoice {
    simple_invoice()
        .with_ubl_version_id("2.2")
        .with_invoice_type_code("380")
        .with_due_date(date(2026, 11, 1))
        .with_contract_document_reference(DocumentReference::new("123Test"))
        .with_buyer_reference("SomeReference")
        .with_invoice_period(
            Period::new()
                .with_start_date(date(2026, 10, 1))
                .with_end_date(date(2026, 11, 1)),
        )
        .with_note("#PMT#…")
        .with_note("#PMD#…")
        .with_note("#AAB#…")
}

#[test]
fn invoice_with_three_notes_is_schema_valid() {
    let xml = invoice_with_three_notes().to_xml();

    assert_schema_valid(&xml, "Invoice");
}

#[test]
fn invoice_keeps_every_note() {
    let invoice = invoice_with_three_notes();

    assert_eq!(invoice.note.len(), 3);
}

#[test]
fn invoice_keeps_the_first_note_first() {
    let invoice = invoice_with_three_notes();

    assert_eq!(invoice.note[0].value, "#PMT#…");
}

#[test]
fn invoice_reads_its_notes_back_in_the_order_they_were_written() {
    let xml = invoice_with_three_notes().to_xml();

    let notes: Vec<_> = Invoice::from_xml(&xml)
        .expect("a written invoice can be read")
        .note
        .into_iter()
        .map(|note| note.value)
        .collect();

    assert_eq!(notes, ["#PMT#…", "#PMD#…", "#AAB#…"]);
}
