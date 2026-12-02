//! Reads an invoice from a file and prints what is in it.
//!
//! ```sh
//! cargo run --example read_invoice -- path/to/invoice.xml
//! ```
//!
//! Without argument the example reads the OASIS sample invoice from the test
//! fixtures.

use std::error::Error;
use std::path::PathBuf;

use ubl_invoice::Document;
use ubl_invoice::cac::Party;
use ubl_invoice::documents::Invoice;

fn sample_invoice() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/UBL-Invoice-2.1-Example.xml")
}

/// The first name of a party. UBL allows several names, for example one per
/// language, and none at all.
fn name_of(party: Option<&Party>) -> &str {
    party
        .and_then(|party| party.party_name.first())
        .map_or("(unnamed)", |name| name.name.value.as_str())
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args()
        .nth(1)
        .map_or_else(sample_invoice, PathBuf::from);
    let invoice = Invoice::from_xml(&std::fs::read_to_string(&path)?)?;

    println!("Invoice {} of {}", invoice.id.value, invoice.issue_date);
    println!(
        "From: {}",
        name_of(invoice.accounting_supplier_party.party.as_deref())
    );
    println!(
        "To:   {}",
        name_of(invoice.accounting_customer_party.party.as_deref())
    );

    println!("Lines:");
    for line in &invoice.invoice_line {
        // Mandatory elements are plain fields; optional ones are an `Option`.
        let description = line
            .item
            .name
            .as_ref()
            .map_or("(no name)", |name| name.value.as_str());
        let quantity = line
            .invoiced_quantity
            .as_ref()
            .map_or_else(|| "-".to_owned(), |quantity| quantity.value.to_string());
        println!(
            "  {:>3}  {:<40} {:>8} x  {:>10} {}",
            line.id.value,
            description,
            quantity,
            line.line_extension_amount.value,
            line.line_extension_amount.currency_id,
        );
    }

    let payable = &invoice.legal_monetary_total.payable_amount;
    println!("Payable: {} {}", payable.value, payable.currency_id);

    for reference in &invoice.additional_document_reference {
        let embedded = reference
            .attachment
            .as_ref()
            .and_then(|attachment| attachment.embedded_document_binary_object.as_ref());
        if let Some(embedded) = embedded {
            // `to_bytes` decodes the Base64 content, ready to write to a file.
            let size = embedded.to_bytes()?.len();
            let filename = embedded.filename.as_deref().unwrap_or("(unnamed)");
            println!(
                "Attachment: {filename} ({}, {size} bytes)",
                embedded.mime_code
            );
        }
    }
    Ok(())
}
