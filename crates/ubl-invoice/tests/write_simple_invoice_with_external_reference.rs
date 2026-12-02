//! Writes an invoice with an external document reference. Ported from
//! `Write/SimpleInvoiceWithExternalReferenceTest.php`.

mod common;

use common::{assert_schema_valid, rich_invoice};
use ubl_invoice::Document;
use ubl_invoice::cac::{Attachment, DocumentReference, ExternalReference};
use ubl_invoice::documents::Invoice;

fn invoice_with_timesheet_link() -> Invoice {
    let reference = DocumentReference::new("Doc1")
        .with_document_type("Timesheet")
        .with_attachment(Attachment::new().with_external_reference(
            ExternalReference::new().with_uri("http://www.suppliersite.eu/sheet001.html"),
        ));
    rich_invoice().with_additional_document_reference(reference)
}

#[test]
fn invoice_with_external_document_reference_is_schema_valid() {
    let xml = invoice_with_timesheet_link().to_xml();

    assert_schema_valid(&xml, "Invoice");
}

#[test]
fn invoice_writes_the_uri_of_the_external_reference() {
    let xml = invoice_with_timesheet_link().to_xml();

    assert!(
        xml.contains("<cbc:URI>http://www.suppliersite.eu/sheet001.html</cbc:URI>"),
        "{xml}"
    );
}
