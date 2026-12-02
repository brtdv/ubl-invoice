//! Writes an invoice with a PDF embedded as base64. Ported from `Write/SimpleInvoiceWithInlinePdfTest.php`.

mod common;

use common::{assert_schema_valid, base64_encode, fixture_bytes, rich_invoice};
use ubl_invoice::Document;
use ubl_invoice::cac::{Attachment, DocumentReference};
use ubl_invoice::documents::Invoice;
use ubl_invoice::types::BinaryObject;

fn invoice_with_inline_pdf() -> Invoice {
    let pdf = BinaryObject::new(
        base64_encode(&fixture_bytes("SampleInvoice.pdf")),
        "application/pdf",
    )
    .with_filename("Invoice.pdf");
    let reference = DocumentReference::new("Invoice.pdf")
        .with_attachment(Attachment::new().with_embedded_document_binary_object(pdf));
    rich_invoice().with_additional_document_reference(reference)
}

#[test]
fn invoice_with_inline_pdf_is_schema_valid() {
    let xml = invoice_with_inline_pdf().to_xml();

    assert_schema_valid(&xml, "Invoice");
}

#[test]
fn invoice_writes_the_mime_code_and_filename_of_the_embedded_pdf() {
    let xml = invoice_with_inline_pdf().to_xml();

    assert!(
        xml.contains(r#"mimeCode="application/pdf""#) && xml.contains(r#"filename="Invoice.pdf""#),
        "{xml}"
    );
}

#[test]
fn invoice_reads_the_embedded_pdf_back_unchanged() {
    let invoice = invoice_with_inline_pdf();

    let reread = Invoice::from_xml(&invoice.to_xml()).expect("a written invoice can be read");

    assert_eq!(
        reread.additional_document_reference,
        invoice.additional_document_reference
    );
}
