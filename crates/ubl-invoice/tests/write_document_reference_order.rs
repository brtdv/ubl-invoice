//! Writes document references in the order the schema sequence demands. Ported from
//! `Write/DocumentReferenceOrderTest.php`.
//!
//! Not ported: `DebitNote` has no originator document reference in UBL 2.1,
//! so the debit note expectation of the PHP test lacks that element.

mod common;

use common::{simple_credit_note, simple_debit_note, simple_invoice};
use ubl_invoice::Document;
use ubl_invoice::cac::{BillingReference, DocumentReference, OrderReference, ProjectReference};

fn document_reference(id: &str) -> DocumentReference {
    DocumentReference::new(id)
}

fn billing_reference() -> BillingReference {
    BillingReference::new().with_invoice_document_reference(document_reference("PREC-1"))
}

/// The direct children of the root whose name ends in `Reference`, in
/// document order.
///
/// The writer indents with two spaces per level, so a direct child of the
/// root is a line with exactly two leading spaces. Closing tags are skipped
/// so that every element is counted once.
fn reference_elements_in(xml: &str) -> Vec<&str> {
    xml.lines()
        .filter_map(|line| {
            line.strip_prefix("  <")
                .filter(|rest| !rest.starts_with([' ', '/']))
        })
        .filter_map(|rest| rest.split_once(':')?.1.strip_suffix('>'))
        .filter(|name| name.ends_with("Reference"))
        .collect()
}

#[test]
fn invoice_writes_document_references_in_schema_order() {
    let invoice = simple_invoice()
        .with_project_reference(ProjectReference::new("PRJ-1"))
        .with_additional_document_reference(document_reference("ADD-1"))
        .with_contract_document_reference(document_reference("CTR-1"))
        .with_originator_document_reference(document_reference("ORIG-1"))
        .with_receipt_document_reference(document_reference("RCPT-1"))
        .with_despatch_document_reference(document_reference("DESP-1"))
        .with_billing_reference(billing_reference())
        .with_order_reference(OrderReference::new("ORD-1"));

    let xml = invoice.to_xml();

    assert_eq!(
        reference_elements_in(&xml),
        [
            "OrderReference",
            "BillingReference",
            "DespatchDocumentReference",
            "ReceiptDocumentReference",
            "OriginatorDocumentReference",
            "ContractDocumentReference",
            "AdditionalDocumentReference",
            "ProjectReference",
        ]
    );
}

#[test]
fn credit_note_writes_document_references_in_schema_order() {
    let credit_note = simple_credit_note()
        .with_originator_document_reference(document_reference("ORIG-1"))
        .with_additional_document_reference(document_reference("ADD-1"))
        .with_contract_document_reference(document_reference("CTR-1"))
        .with_receipt_document_reference(document_reference("RCPT-1"))
        .with_despatch_document_reference(document_reference("DESP-1"))
        .with_billing_reference(billing_reference())
        .with_order_reference(OrderReference::new("ORD-1"));

    let xml = credit_note.to_xml();

    assert_eq!(
        reference_elements_in(&xml),
        [
            "OrderReference",
            "BillingReference",
            "DespatchDocumentReference",
            "ReceiptDocumentReference",
            "ContractDocumentReference",
            "AdditionalDocumentReference",
            "OriginatorDocumentReference",
        ]
    );
}

#[test]
fn debit_note_writes_document_references_in_schema_order() {
    let debit_note = simple_debit_note()
        .with_additional_document_reference(document_reference("ADD-1"))
        .with_contract_document_reference(document_reference("CTR-1"))
        .with_receipt_document_reference(document_reference("RCPT-1"))
        .with_despatch_document_reference(document_reference("DESP-1"))
        .with_billing_reference(billing_reference())
        .with_order_reference(OrderReference::new("ORD-1"));

    let xml = debit_note.to_xml();

    assert_eq!(
        reference_elements_in(&xml),
        [
            "OrderReference",
            "BillingReference",
            "DespatchDocumentReference",
            "ReceiptDocumentReference",
            "ContractDocumentReference",
            "AdditionalDocumentReference",
        ]
    );
}

#[test]
fn invoice_omits_document_references_that_are_not_set() {
    let invoice = simple_invoice()
        .with_contract_document_reference(document_reference("CTR-1"))
        .with_receipt_document_reference(document_reference("RCPT-1"))
        .with_billing_reference(billing_reference())
        .with_order_reference(OrderReference::new("ORD-1"));

    let xml = invoice.to_xml();

    assert_eq!(
        reference_elements_in(&xml),
        [
            "OrderReference",
            "BillingReference",
            "ReceiptDocumentReference",
            "ContractDocumentReference",
        ]
    );
}
