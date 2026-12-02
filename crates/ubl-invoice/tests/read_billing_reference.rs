//! Reads one or more `cac:BillingReference` elements of a credit note. Ported from
//! `Read/BillingReferenceTest.php`.
//!
//! The PHP XML has no credit note line; the schema requires one, so the
//! shared XML adds a minimal line.

mod common;

use common::{NAMED_PARTIES, date, ubl_xml};
use ubl_invoice::Document;
use ubl_invoice::documents::CreditNote;
use ubl_invoice::types::Identifier;

fn credit_note_xml(billing_references: &str) -> String {
    ubl_xml(
        "CreditNote",
        &format!(
            r#"<cbc:UBLVersionID>2.1</cbc:UBLVersionID>
    <cbc:ID>CN-1</cbc:ID>
    <cbc:IssueDate>2026-11-01</cbc:IssueDate>
    <cbc:CreditNoteTypeCode>381</cbc:CreditNoteTypeCode>
    <cbc:DocumentCurrencyCode>EUR</cbc:DocumentCurrencyCode>
    {billing_references}{NAMED_PARTIES}
    <cac:TaxTotal><cbc:TaxAmount currencyID="EUR">0</cbc:TaxAmount></cac:TaxTotal>
    <cac:LegalMonetaryTotal><cbc:PayableAmount currencyID="EUR">10</cbc:PayableAmount></cac:LegalMonetaryTotal>
    <cac:CreditNoteLine>
        <cbc:ID>1</cbc:ID>
        <cbc:LineExtensionAmount currencyID="EUR">10</cbc:LineExtensionAmount>
        <cac:Item><cbc:Name>Product</cbc:Name></cac:Item>
    </cac:CreditNoteLine>"#
        ),
    )
}

fn billing_reference_xml(invoice_id: &str, issue_date: &str) -> String {
    format!(
        "<cac:BillingReference><cac:InvoiceDocumentReference><cbc:ID>{invoice_id}</cbc:ID><cbc:IssueDate>{issue_date}</cbc:IssueDate></cac:InvoiceDocumentReference></cac:BillingReference>"
    )
}

fn two_billing_references() -> CreditNote {
    let references = billing_reference_xml("INV-1234", "2026-10-01")
        + &billing_reference_xml("INV-5678", "2026-10-15");
    CreditNote::from_xml(&credit_note_xml(&references)).expect("the credit note is readable")
}

fn invoice_id_of(credit_note: &CreditNote, index: usize) -> &Identifier {
    &credit_note.billing_reference[index]
        .invoice_document_reference
        .as_ref()
        .expect("the billing reference points to an invoice")
        .id
}

#[test]
fn credit_note_reads_every_billing_reference() {
    let credit_note = two_billing_references();

    assert_eq!(credit_note.billing_reference.len(), 2);
}

#[test]
fn credit_note_reads_the_first_billing_reference_first() {
    let credit_note = two_billing_references();

    assert_eq!(invoice_id_of(&credit_note, 0), &Identifier::new("INV-1234"));
}

#[test]
fn credit_note_reads_the_second_billing_reference_second() {
    let credit_note = two_billing_references();

    assert_eq!(invoice_id_of(&credit_note, 1), &Identifier::new("INV-5678"));
}

#[test]
fn credit_note_reads_the_issue_date_of_a_billing_reference() {
    let credit_note = two_billing_references();

    let reference = credit_note.billing_reference[1]
        .invoice_document_reference
        .as_ref()
        .expect("an invoice reference");

    assert_eq!(reference.issue_date, Some(date(2026, 10, 15)));
}

#[test]
fn credit_note_reads_a_single_billing_reference() {
    let xml = credit_note_xml(&billing_reference_xml("INV-1234", "2026-10-01"));

    let credit_note = CreditNote::from_xml(&xml).expect("the credit note is readable");

    assert_eq!(credit_note.billing_reference.len(), 1);
}

#[test]
fn credit_note_without_billing_reference_reads_an_empty_list() {
    let credit_note =
        CreditNote::from_xml(&credit_note_xml("")).expect("the credit note is readable");

    assert_eq!(credit_note.billing_reference, []);
}
