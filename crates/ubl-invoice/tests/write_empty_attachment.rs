//! Writes an additional document reference without an attachment. Ported from `Write/EmptyAttachmentTest.php`.
//!
//! The PHP test builds an `Attachment` from a file but never attaches it, so
//! the document under test only carries a document type code. Only the UBL 2.1
//! schemas are available, so the PHP validation against 2.2 runs against 2.1.

mod common;

use common::{assert_schema_valid, rich_invoice};
use ubl_invoice::Document;
use ubl_invoice::cac::DocumentReference;
use ubl_invoice::documents::Invoice;

fn invoice_with_reference_without_attachment() -> Invoice {
    rich_invoice().with_additional_document_reference(
        DocumentReference::new("SomeID").with_document_type_code("130"),
    )
}

#[test]
fn invoice_with_reference_without_attachment_is_schema_valid() {
    let xml = invoice_with_reference_without_attachment().to_xml();

    assert_schema_valid(&xml, "Invoice");
}

#[test]
fn invoice_writes_the_document_type_code_of_a_reference() {
    let xml = invoice_with_reference_without_attachment().to_xml();

    assert!(
        xml.contains("<cbc:DocumentTypeCode>130</cbc:DocumentTypeCode>"),
        "{xml}"
    );
}

#[test]
fn invoice_writes_no_attachment_element_when_the_reference_has_none() {
    let xml = invoice_with_reference_without_attachment().to_xml();

    assert!(!xml.contains("<cac:Attachment>"), "{xml}");
}
