//! Embeds a PDF in an invoice and links to a second document by URL.
//!
//! ```sh
//! cargo run --example invoice_with_attachment -- path/to/invoice.pdf > invoice.xml
//! ```
//!
//! Without argument the example embeds the sample PDF from the test fixtures.

use std::error::Error;
use std::path::PathBuf;

use chrono::NaiveDate;
use ubl_invoice::cac::{
    Attachment, CustomerParty, DocumentReference, ExternalReference, InvoiceLine, Item,
    MonetaryTotal, SupplierParty,
};
use ubl_invoice::documents::Invoice;
use ubl_invoice::types::{Amount, BinaryObject};
use ubl_invoice::{Decimal, Document};

fn sample_pdf() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/SampleInvoice.pdf")
}

fn main() -> Result<(), Box<dyn Error>> {
    let pdf_path = std::env::args()
        .nth(1)
        .map_or_else(sample_pdf, PathBuf::from);
    let filename = pdf_path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or("the path has no file name")?
        .to_owned();
    let pdf = std::fs::read(&pdf_path)?;

    // The XML carries the file as Base64; `from_bytes` does the encoding.
    let embedded = DocumentReference::new("INV-2026-001")
        .with_document_description("The invoice as PDF")
        .with_attachment(Attachment::new().with_embedded_document_binary_object(
            BinaryObject::from_bytes(&pdf, "application/pdf").with_filename(filename),
        ));
    let linked = DocumentReference::new("TERMS")
        .with_document_description("General terms and conditions")
        .with_attachment(Attachment::new().with_external_reference(
            ExternalReference::new().with_uri("https://example.com/terms.pdf"),
        ));

    let amount = Amount::new("100.00".parse::<Decimal>()?, "EUR");
    let invoice = Invoice::new(
        "INV-2026-001",
        NaiveDate::from_ymd_opt(2026, 3, 9).ok_or("invalid issue date")?,
        SupplierParty::new(),
        CustomerParty::new(),
        MonetaryTotal::new(amount.clone()),
        vec![InvoiceLine::new(
            "1",
            amount,
            Item::new().with_name("Consulting"),
        )],
    )
    .with_additional_document_reference(embedded)
    .with_additional_document_reference(linked);

    print!("{}", invoice.to_xml());
    Ok(())
}
