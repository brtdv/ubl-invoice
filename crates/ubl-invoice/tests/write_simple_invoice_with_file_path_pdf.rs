//! Writes an invoice with a PDF read from a file. Ported from `Write/SimpleInvoiceWithFilePathPdfTest.php`.
//!
//! Not ported: `Attachment::setFilePath`, which reads the file, guesses its
//! mime type and encodes it while writing. The Rust model only holds an
//! embedded `BinaryObject`, so the test reads the fixture itself and attaches
//! it under the file name and mime type the PHP writer derives.

mod common;

use common::{assert_schema_valid, base64_encode, fixture_bytes, rich_invoice};
use ubl_invoice::Document;
use ubl_invoice::cac::{Attachment, DocumentReference};
use ubl_invoice::documents::Invoice;
use ubl_invoice::types::BinaryObject;

fn invoice_with_pdf_from_file() -> Invoice {
    let pdf = BinaryObject::new(
        base64_encode(&fixture_bytes("SampleInvoice.pdf")),
        "application/pdf",
    )
    .with_filename("SampleInvoice.pdf");
    let reference = DocumentReference::new("SampleInvoice")
        .with_attachment(Attachment::new().with_embedded_document_binary_object(pdf));
    rich_invoice().with_additional_document_reference(reference)
}

#[test]
fn invoice_with_pdf_from_file_is_schema_valid() {
    let xml = invoice_with_pdf_from_file().to_xml();

    assert_schema_valid(&xml, "Invoice");
}

#[test]
fn invoice_writes_the_file_name_of_the_embedded_pdf() {
    let xml = invoice_with_pdf_from_file().to_xml();

    assert!(xml.contains(r#"filename="SampleInvoice.pdf""#), "{xml}");
}

#[test]
fn invoice_writes_the_pdf_as_base64() {
    let xml = invoice_with_pdf_from_file().to_xml();

    // Every PDF starts with `%PDF`, which encodes to `JVBERi`.
    assert!(xml.contains(">JVBERi"), "{xml}");
}
