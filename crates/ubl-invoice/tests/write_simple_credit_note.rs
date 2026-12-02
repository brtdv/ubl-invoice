//! Writes a plain UBL 2.1 credit note. Ported from `Write/SimpleCreditNoteTest.php`.

mod common;

use common::{assert_schema_valid, simple_credit_note};
use ubl_invoice::Document;

#[test]
fn credit_note_with_parties_lines_and_totals_is_schema_valid() {
    let credit_note = simple_credit_note()
        .with_copy_indicator(false)
        .with_credit_note_type_code("381");

    assert_schema_valid(&credit_note.to_xml(), "CreditNote");
}

#[test]
fn credit_note_writes_its_type_code_under_the_credit_note_element_name() {
    let xml = simple_credit_note()
        .with_credit_note_type_code("381")
        .to_xml();

    assert!(
        xml.contains("<cbc:CreditNoteTypeCode>381</cbc:CreditNoteTypeCode>"),
        "{xml}"
    );
}
