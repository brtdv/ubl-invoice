//! Writes several billing references on a credit note. Ported from `Write/BillingReferenceCreditNoteTest.php`.

mod common;

use common::{assert_schema_valid, date, simple_credit_note};
use ubl_invoice::Document;
use ubl_invoice::cac::{BillingReference, DocumentReference};
use ubl_invoice::documents::CreditNote;

fn billing_reference(invoice_id: &str) -> BillingReference {
    BillingReference::new().with_invoice_document_reference(
        DocumentReference::new(invoice_id).with_issue_date(date(2026, 10, 1)),
    )
}

fn credit_note_with_two_billing_references() -> CreditNote {
    simple_credit_note()
        .with_copy_indicator(false)
        .with_credit_note_type_code("381")
        .with_billing_reference(billing_reference("INV-1234"))
        .with_billing_reference(billing_reference("INV-5678"))
}

#[test]
fn credit_note_with_two_billing_references_is_schema_valid() {
    let xml = credit_note_with_two_billing_references().to_xml();

    assert_schema_valid(&xml, "CreditNote");
}

#[test]
fn credit_note_writes_one_element_per_billing_reference() {
    let xml = credit_note_with_two_billing_references().to_xml();

    assert_eq!(xml.matches("<cac:BillingReference>").count(), 2, "{xml}");
}

#[test]
fn credit_note_writes_the_billing_references_in_the_order_they_were_added() {
    let xml = credit_note_with_two_billing_references().to_xml();

    let first = xml.find("INV-1234").expect("first reference is written");
    let second = xml.find("INV-5678").expect("second reference is written");
    assert!(first < second, "{xml}");
}
