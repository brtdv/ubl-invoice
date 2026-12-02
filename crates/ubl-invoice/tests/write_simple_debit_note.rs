//! Writes a plain UBL 2.1 debit note. Ported from `Write/SimpleDebitNoteTest.php`.

mod common;

use common::{assert_schema_valid, simple_debit_note};
use ubl_invoice::Document;

#[test]
fn debit_note_with_parties_lines_and_totals_is_schema_valid() {
    let debit_note = simple_debit_note().with_copy_indicator(false);

    assert_schema_valid(&debit_note.to_xml(), "DebitNote");
}

#[test]
fn debit_note_writes_its_total_as_requested_monetary_total() {
    let xml = simple_debit_note().to_xml();

    assert!(xml.contains("<cac:RequestedMonetaryTotal>"), "{xml}");
}
