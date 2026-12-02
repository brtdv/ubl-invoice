//! Writes a despatch document reference on an invoice. Ported from `Write/DespatchDocumentReferenceTest.php`.
//!
//! Only the UBL 2.1 schemas are available, and every element used here exists
//! in both 2.1 and 2.2, so the PHP validation against 2.2 runs against 2.1.

mod common;

use common::{assert_schema_valid, date, simple_invoice};
use ubl_invoice::Document;
use ubl_invoice::cac::DocumentReference;
use ubl_invoice::documents::Invoice;

fn invoice_with_despatch_reference() -> Invoice {
    simple_invoice()
        .with_ubl_version_id("2.2")
        .with_copy_indicator(false)
        .with_invoice_type_code("380")
        .with_due_date(date(2026, 11, 1))
        .with_despatch_document_reference(DocumentReference::new("DESP-2024-001"))
        .with_buyer_reference("SomeReference")
}

#[test]
fn invoice_with_despatch_document_reference_is_schema_valid() {
    let xml = invoice_with_despatch_reference().to_xml();

    assert_schema_valid(&xml, "Invoice");
}

#[test]
fn invoice_writes_the_despatch_document_reference_element() {
    let xml = invoice_with_despatch_reference().to_xml();

    assert!(xml.contains("<cac:DespatchDocumentReference>"), "{xml}");
}

#[test]
fn invoice_writes_the_despatch_document_reference_id() {
    let xml = invoice_with_despatch_reference().to_xml();

    assert!(xml.contains("<cbc:ID>DESP-2024-001</cbc:ID>"), "{xml}");
}
