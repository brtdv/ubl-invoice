//! Writes a contract document reference with a buyer reference and invoice period. Ported from
//! `Write/ContractDocumentReferenceTest.php`.
//!
//! Only the UBL 2.1 schemas are available, and every element used here exists
//! in both 2.1 and 2.2, so the PHP validation against 2.2 runs against 2.1.

mod common;

use common::{assert_schema_valid, date, simple_invoice};
use ubl_invoice::Document;
use ubl_invoice::cac::{DocumentReference, Period};
use ubl_invoice::documents::Invoice;

fn invoice_with_contract() -> Invoice {
    simple_invoice()
        .with_ubl_version_id("2.2")
        .with_copy_indicator(false)
        .with_invoice_type_code("380")
        .with_due_date(date(2026, 11, 1))
        .with_contract_document_reference(DocumentReference::new("123Test"))
        .with_buyer_reference("SomeReference")
        .with_invoice_period(
            Period::new()
                .with_start_date(date(2026, 10, 1))
                .with_end_date(date(2026, 11, 1)),
        )
}

#[test]
fn invoice_with_contract_document_reference_is_schema_valid() {
    let xml = invoice_with_contract().to_xml();

    assert_schema_valid(&xml, "Invoice");
}

#[test]
fn invoice_writes_the_contract_document_reference_id() {
    let xml = invoice_with_contract().to_xml();

    assert!(
        xml.contains("<cac:ContractDocumentReference>\n    <cbc:ID>123Test</cbc:ID>"),
        "{xml}"
    );
}
