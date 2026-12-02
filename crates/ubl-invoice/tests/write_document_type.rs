//! Writes the document type of an additional document reference. Ported from `Write/DocumentTypeTest.php`.
//!
//! Only the UBL 2.1 schemas are available, and every element used here exists
//! in both 2.1 and 2.2, so the PHP validation against 2.2 runs against 2.1.

mod common;

use common::{assert_schema_valid, rich_invoice};
use ubl_invoice::Document;
use ubl_invoice::cac::DocumentReference;
use ubl_invoice::documents::Invoice;

fn invoice_with_document_type() -> Invoice {
    rich_invoice().with_additional_document_reference(
        DocumentReference::new("SomeID").with_document_type("CommercialInvoice"),
    )
}

#[test]
fn invoice_with_document_type_is_schema_valid() {
    let xml = invoice_with_document_type().to_xml();

    assert_schema_valid(&xml, "Invoice");
}

#[test]
fn invoice_writes_the_document_type_of_a_reference() {
    let xml = invoice_with_document_type().to_xml();

    assert!(
        xml.contains("<cbc:DocumentType>CommercialInvoice</cbc:DocumentType>"),
        "{xml}"
    );
}
