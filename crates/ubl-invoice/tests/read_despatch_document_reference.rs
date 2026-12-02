//! Reads the despatch document reference of an invoice. Ported from `Read/DespatchDocumentReferenceTest.php`.

mod common;

use common::fixture;
use ubl_invoice::Document;
use ubl_invoice::documents::Invoice;
use ubl_invoice::types::Identifier;

#[test]
fn invoice_reads_the_despatch_document_reference_id() {
    let invoice = Invoice::from_xml(&fixture("DespatchDocumentReferenceTest.xml"))
        .expect("the fixture is readable");

    let ids: Vec<_> = invoice
        .despatch_document_reference
        .iter()
        .map(|reference| reference.id.clone())
        .collect();

    assert_eq!(ids, [Identifier::new("DESP-2024-001")]);
}
