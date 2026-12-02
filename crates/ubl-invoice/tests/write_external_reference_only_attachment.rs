//! Writes an attachment that only points to an external URI. Ported from
//! `Write/ExternalReferenceOnlyAttachmentTest.php`.

mod common;

use common::{assert_schema_valid, rich_invoice, simple_invoice};
use ubl_invoice::Document;
use ubl_invoice::cac::{Attachment, DocumentReference, ExternalReference};
use ubl_invoice::documents::Invoice;

const PAYMENT_LINK: &str = "https://payment.quickpay.net/payments/abc123";

fn payment_link_reference() -> DocumentReference {
    DocumentReference::new("PaymentLink")
        .with_document_description("Payment link for invoice")
        .with_attachment(
            Attachment::new()
                .with_external_reference(ExternalReference::new().with_uri(PAYMENT_LINK)),
        )
}

fn invoice_with_payment_link() -> Invoice {
    simple_invoice().with_additional_document_reference(payment_link_reference())
}

#[test]
fn invoice_with_external_reference_only_attachment_is_schema_valid() {
    let xml = rich_invoice()
        .with_additional_document_reference(payment_link_reference())
        .to_xml();

    assert_schema_valid(&xml, "Invoice");
}

#[test]
fn attachment_writes_the_external_reference_element() {
    let xml = invoice_with_payment_link().to_xml();

    assert!(xml.contains("ExternalReference"), "{xml}");
}

#[test]
fn attachment_writes_the_external_uri() {
    let xml = invoice_with_payment_link().to_xml();

    assert!(xml.contains(PAYMENT_LINK), "{xml}");
}

#[test]
fn attachment_without_a_binary_object_writes_no_embedded_document() {
    let xml = invoice_with_payment_link().to_xml();

    assert!(!xml.contains("EmbeddedDocumentBinaryObject"), "{xml}");
}
