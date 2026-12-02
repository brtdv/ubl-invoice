//! Writes `cac:AddressLine` inside postal addresses. Ported from `Write/AddressLineTest.php`.
//!
//! Not ported: `testSetAddressLinesReplacesExisting`. It exercises the PHP
//! `setAddressLines` setter; in Rust the field is a public `Vec`, so there is
//! no replacement behaviour of the library to test.

mod common;

use common::{assert_schema_valid, named_party, simple_invoice};
use ubl_invoice::Document;
use ubl_invoice::cac::{Address, AddressLine, Country, CustomerParty, SupplierParty};
use ubl_invoice::documents::Invoice;

fn copenhagen_address() -> Address {
    Address::new()
        .with_street_name("Main Street 123")
        .with_additional_street_name("Building A")
        .with_address_line(AddressLine::new("3rd Floor"))
        .with_address_line(AddressLine::new("Suite 5"))
        .with_city_name("Copenhagen")
        .with_postal_zone("1000")
        .with_country(Country::new().with_identification_code("DK"))
}

fn invoice_with_supplier_address(address: Address) -> Invoice {
    let mut invoice = simple_invoice();
    invoice.accounting_supplier_party = Box::new(
        SupplierParty::new()
            .with_party(named_party("Supplier Company Name").with_postal_address(address)),
    );
    invoice.accounting_customer_party =
        Box::new(CustomerParty::new().with_party(named_party("My client")));
    invoice
}

#[test]
fn address_with_lines_writes_an_address_line_element() {
    let xml = invoice_with_supplier_address(copenhagen_address()).to_xml();

    assert!(xml.contains("<cac:AddressLine>"), "{xml}");
}

#[test]
fn address_with_lines_writes_the_first_line() {
    let xml = invoice_with_supplier_address(copenhagen_address()).to_xml();

    assert!(xml.contains("<cbc:Line>3rd Floor</cbc:Line>"), "{xml}");
}

#[test]
fn address_with_lines_writes_the_second_line() {
    let xml = invoice_with_supplier_address(copenhagen_address()).to_xml();

    assert!(xml.contains("<cbc:Line>Suite 5</cbc:Line>"), "{xml}");
}

#[test]
fn invoice_with_address_lines_is_schema_valid() {
    let xml = invoice_with_supplier_address(copenhagen_address()).to_xml();

    assert_schema_valid(&xml, "Invoice");
}

#[test]
fn new_address_has_no_address_lines() {
    let address = Address::new();

    assert_eq!(address.address_line, []);
}

#[test]
fn address_without_lines_writes_no_address_line_element() {
    let xml = simple_invoice().to_xml();

    assert!(!xml.contains("<cac:AddressLine>"), "{xml}");
}

#[test]
fn invoice_with_address_without_lines_is_schema_valid() {
    assert_schema_valid(&simple_invoice().to_xml(), "Invoice");
}
