//! Writes an invoice shaped after the EN 16931 rules. Ported from `Write/EN16931Test.php`.
//!
//! Not ported: the PHP test posts the document to the Helger SOAP validation
//! service and asserts `SUCCESS`. That needs network access and checks the
//! EN 16931 Schematron rules, which belong to the validator crate. Here the
//! document is checked against the UBL schema only.

mod common;

use common::{assert_schema_valid, en16931_invoice};
use ubl_invoice::Document;

#[test]
fn en16931_invoice_is_schema_valid() {
    let xml = en16931_invoice().to_xml();

    assert_schema_valid(&xml, "Invoice");
}

#[test]
fn en16931_invoice_writes_its_customization_id() {
    let xml = en16931_invoice().to_xml();

    assert!(
        xml.contains("<cbc:CustomizationID>urn:cen.eu:en16931:2017</cbc:CustomizationID>"),
        "{xml}"
    );
}

#[test]
fn en16931_invoice_writes_the_payee_financial_account() {
    let xml = en16931_invoice().to_xml();

    assert!(xml.contains("<cbc:ID>NL00RABO0000000000</cbc:ID>"), "{xml}");
}

#[test]
fn en16931_invoice_writes_the_payment_terms_note() {
    let xml = en16931_invoice().to_xml();

    assert!(xml.contains("<cbc:Note>30 days net</cbc:Note>"), "{xml}");
}

#[test]
fn en16931_invoice_writes_a_zero_payable_rounding_amount_with_two_decimals() {
    let xml = en16931_invoice().to_xml();

    assert!(
        xml.contains(
            r#"<cbc:PayableRoundingAmount currencyID="EUR">0.00</cbc:PayableRoundingAmount>"#
        ),
        "{xml}"
    );
}
