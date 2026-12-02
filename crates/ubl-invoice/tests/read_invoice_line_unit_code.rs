//! Reads the unit code attributes of invoice line and credit note line quantities. Ported from
//! `Read/InvoiceLineUnitCodeTest.php`.
//!
//! The PHP XML leaves out the item of its line; the schema requires one, so
//! the document below carries a minimal item.

mod common;

use common::{NAMED_PARTIES, ubl_xml};
use rust_decimal::Decimal;
use ubl_invoice::Document;
use ubl_invoice::documents::{CreditNote, Invoice};

/// A complete minimal document whose line quantity carries unit code attributes.
fn document_xml(root: &str, quantity_tag: &str) -> String {
    ubl_xml(
        root,
        &format!(
            r#"<cbc:UBLVersionID>2.1</cbc:UBLVersionID>
    <cbc:ID>123</cbc:ID>
    <cbc:IssueDate>2024-01-01</cbc:IssueDate>
    <cbc:DocumentCurrencyCode>EUR</cbc:DocumentCurrencyCode>
    {NAMED_PARTIES}
    <cac:TaxTotal><cbc:TaxAmount currencyID="EUR">21.00</cbc:TaxAmount></cac:TaxTotal>
    <cac:LegalMonetaryTotal><cbc:PayableAmount currencyID="EUR">121.00</cbc:PayableAmount></cac:LegalMonetaryTotal>
    <cac:{root}Line>
        <cbc:ID>1</cbc:ID>
        <cbc:{quantity_tag} unitCode="HUR" unitCodeListID="UNECERec20">2</cbc:{quantity_tag}>
        <cbc:LineExtensionAmount currencyID="EUR">100.00</cbc:LineExtensionAmount>
        <cac:Item><cbc:Name>Consulting</cbc:Name></cac:Item>
    </cac:{root}Line>"#
        ),
    )
}

fn invoice() -> Invoice {
    Invoice::from_xml(&document_xml("Invoice", "InvoicedQuantity"))
        .expect("the invoice is readable")
}

fn credit_note() -> CreditNote {
    CreditNote::from_xml(&document_xml("CreditNote", "CreditedQuantity"))
        .expect("the credit note is readable")
}

#[test]
fn invoice_line_reads_the_quantity_value() {
    let quantity = invoice().invoice_line[0]
        .invoiced_quantity
        .clone()
        .expect("the line has a quantity");

    assert_eq!(quantity.value, Decimal::from(2));
}

#[test]
fn invoice_line_reads_the_unit_code_attribute_of_its_quantity() {
    let quantity = invoice().invoice_line[0]
        .invoiced_quantity
        .clone()
        .expect("the line has a quantity");

    assert_eq!(quantity.unit_code.as_deref(), Some("HUR"));
}

#[test]
fn invoice_line_reads_the_unit_code_list_attribute_of_its_quantity() {
    let quantity = invoice().invoice_line[0]
        .invoiced_quantity
        .clone()
        .expect("the line has a quantity");

    assert_eq!(quantity.unit_code_list_id.as_deref(), Some("UNECERec20"));
}

#[test]
fn credit_note_line_reads_the_quantity_value() {
    let quantity = credit_note().credit_note_line[0]
        .credited_quantity
        .clone()
        .expect("the line has a quantity");

    assert_eq!(quantity.value, Decimal::from(2));
}

#[test]
fn credit_note_line_reads_the_unit_code_attribute_of_its_quantity() {
    let quantity = credit_note().credit_note_line[0]
        .credited_quantity
        .clone()
        .expect("the line has a quantity");

    assert_eq!(quantity.unit_code.as_deref(), Some("HUR"));
}

#[test]
fn credit_note_line_reads_the_unit_code_list_attribute_of_its_quantity() {
    let quantity = credit_note().credit_note_line[0]
        .credited_quantity
        .clone()
        .expect("the line has a quantity");

    assert_eq!(quantity.unit_code_list_id.as_deref(), Some("UNECERec20"));
}
