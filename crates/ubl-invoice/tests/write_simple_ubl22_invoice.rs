//! Writes an invoice that declares UBL version 2.2. Ported from `Write/SimpleUBL22InvoiceTest.php`.
//!
//! Only the UBL 2.1 schemas are available, and every element used here exists
//! in both versions, so the output is validated against the 2.1 schema.

mod common;

use common::{assert_schema_valid, invoice_line, simple_invoice};
use ubl_invoice::Document;
use ubl_invoice::cac::Price;
use ubl_invoice::types::Quantity;

use rust_decimal::Decimal;

fn invoice_with_unit_code_list() -> ubl_invoice::documents::Invoice {
    let mut quantity = Quantity::with_unit(Decimal::from(1), "C62");
    quantity.unit_code_list_id = Some("UNECERec20".to_owned());
    let mut invoice = simple_invoice().with_ubl_version_id("2.2");
    invoice.invoice_line = vec![invoice_line("1").with_invoiced_quantity(quantity)];
    invoice
}

#[test]
fn invoice_declaring_ubl_2_2_is_schema_valid() {
    let xml = invoice_with_unit_code_list().to_xml();

    assert_schema_valid(&xml, "Invoice");
}

#[test]
fn invoice_writes_the_declared_ubl_version() {
    let xml = invoice_with_unit_code_list().to_xml();

    assert!(
        xml.contains("<cbc:UBLVersionID>2.2</cbc:UBLVersionID>"),
        "{xml}"
    );
}

#[test]
fn invoice_writes_the_unit_code_list_of_a_quantity() {
    let xml = invoice_with_unit_code_list().to_xml();

    assert!(
        xml.contains(r#"unitCode="C62""#) && xml.contains(r#"unitCodeListID="UNECERec20""#),
        "{xml}"
    );
}

#[test]
fn price_writes_the_unit_code_list_of_its_base_quantity() {
    let mut base_quantity = Quantity::with_unit(Decimal::from(1), "C62");
    base_quantity.unit_code_list_id = Some("UNECERec20".to_owned());
    let mut invoice = invoice_with_unit_code_list();
    invoice.invoice_line[0].price = Some(Box::new(
        Price::new(common::eur(1000, 2)).with_base_quantity(base_quantity),
    ));

    let xml = invoice.to_xml();

    assert_eq!(
        xml.matches(r#"unitCodeListID="UNECERec20""#).count(),
        2,
        "{xml}"
    );
}
