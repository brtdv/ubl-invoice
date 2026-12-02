//! Reads `cac:AddressLine` from postal addresses. Ported from `Read/AddressLineTest.php`.
//!
//! The inline XML of the PHP test leaves out the item of its invoice line. A
//! reader that enforces the schema's mandatory elements needs one, so the
//! shared line carries a minimal item.

mod common;

use common::{SIMPLE_INVOICE_LINE, ZERO_TAX_AND_TOTAL, ubl_xml};
use ubl_invoice::Document;
use ubl_invoice::cac::{Address, Country};
use ubl_invoice::documents::Invoice;
use ubl_invoice::types::{Code, Text};

fn invoice_with_postal_addresses(supplier_address: &str, customer_address: &str) -> Invoice {
    let xml = ubl_xml(
        "Invoice",
        &format!(
            r"<cbc:UBLVersionID>2.1</cbc:UBLVersionID>
    <cbc:ID>123</cbc:ID>
    <cbc:IssueDate>2024-01-01</cbc:IssueDate>
    <cbc:InvoiceTypeCode>380</cbc:InvoiceTypeCode>
    <cbc:DocumentCurrencyCode>EUR</cbc:DocumentCurrencyCode>
    <cac:AccountingSupplierParty><cac:Party><cac:PostalAddress>{supplier_address}</cac:PostalAddress></cac:Party></cac:AccountingSupplierParty>
    <cac:AccountingCustomerParty><cac:Party><cac:PostalAddress>{customer_address}</cac:PostalAddress></cac:Party></cac:AccountingCustomerParty>
    {ZERO_TAX_AND_TOTAL}{SIMPLE_INVOICE_LINE}"
        ),
    );
    Invoice::from_xml(&xml).expect("the invoice is readable")
}

const COPENHAGEN: &str = r"
    <cbc:StreetName>Main Street 123</cbc:StreetName>
    <cbc:AdditionalStreetName>Building A</cbc:AdditionalStreetName>
    <cbc:CityName>Copenhagen</cbc:CityName>
    <cbc:PostalZone>1000</cbc:PostalZone>
    <cac:AddressLine><cbc:Line>3rd Floor</cbc:Line></cac:AddressLine>
    <cac:AddressLine><cbc:Line>Suite 5</cbc:Line></cac:AddressLine>
    <cac:Country><cbc:IdentificationCode>DK</cbc:IdentificationCode></cac:Country>";

const AMSTERDAM: &str = r"
    <cbc:StreetName>Customer Street</cbc:StreetName>
    <cbc:CityName>Amsterdam</cbc:CityName>
    <cbc:PostalZone>1000</cbc:PostalZone>
    <cac:Country><cbc:IdentificationCode>NL</cbc:IdentificationCode></cac:Country>";

fn supplier_address(invoice: &Invoice) -> &Address {
    invoice
        .accounting_supplier_party
        .party
        .as_ref()
        .and_then(|party| party.postal_address.as_deref())
        .expect("the supplier has a postal address")
}

fn customer_address(invoice: &Invoice) -> &Address {
    invoice
        .accounting_customer_party
        .party
        .as_ref()
        .and_then(|party| party.postal_address.as_deref())
        .expect("the customer has a postal address")
}

#[test]
fn address_reads_its_street_name() {
    let invoice = invoice_with_postal_addresses(COPENHAGEN, AMSTERDAM);

    assert_eq!(
        supplier_address(&invoice).street_name,
        Some(Text::new("Main Street 123"))
    );
}

#[test]
fn address_reads_its_additional_street_name() {
    let invoice = invoice_with_postal_addresses(COPENHAGEN, AMSTERDAM);

    assert_eq!(
        supplier_address(&invoice).additional_street_name,
        Some(Text::new("Building A"))
    );
}

#[test]
fn address_reads_its_city_name() {
    let invoice = invoice_with_postal_addresses(COPENHAGEN, AMSTERDAM);

    assert_eq!(
        supplier_address(&invoice).city_name,
        Some(Text::new("Copenhagen"))
    );
}

#[test]
fn address_reads_its_postal_zone() {
    let invoice = invoice_with_postal_addresses(COPENHAGEN, AMSTERDAM);

    assert_eq!(
        supplier_address(&invoice).postal_zone,
        Some(Text::new("1000"))
    );
}

#[test]
fn address_reads_every_address_line() {
    let invoice = invoice_with_postal_addresses(COPENHAGEN, AMSTERDAM);

    assert_eq!(supplier_address(&invoice).address_line.len(), 2);
}

#[test]
fn address_reads_address_lines_in_document_order() {
    let invoice = invoice_with_postal_addresses(COPENHAGEN, AMSTERDAM);

    let lines: Vec<_> = supplier_address(&invoice)
        .address_line
        .iter()
        .map(|line| line.line.clone())
        .collect();

    assert_eq!(lines, [Text::new("3rd Floor"), Text::new("Suite 5")]);
}

#[test]
fn address_with_lines_still_reads_its_country() {
    let invoice = invoice_with_postal_addresses(COPENHAGEN, AMSTERDAM);

    let country: &Country = supplier_address(&invoice)
        .country
        .as_deref()
        .expect("the address has a country");

    assert_eq!(country.identification_code, Some(Code::new("DK")));
}

#[test]
fn address_without_lines_reads_an_empty_list() {
    let invoice = invoice_with_postal_addresses(COPENHAGEN, AMSTERDAM);

    assert_eq!(customer_address(&invoice).address_line, []);
}

#[test]
fn address_reads_a_single_address_line() {
    let single_line = r"
        <cbc:StreetName>Test Street</cbc:StreetName>
        <cbc:CityName>Test City</cbc:CityName>
        <cac:AddressLine><cbc:Line>Only One Line</cbc:Line></cac:AddressLine>
        <cac:Country><cbc:IdentificationCode>BE</cbc:IdentificationCode></cac:Country>";
    let invoice = invoice_with_postal_addresses(single_line, AMSTERDAM);

    let lines: Vec<_> = supplier_address(&invoice)
        .address_line
        .iter()
        .map(|line| line.line.clone())
        .collect();

    assert_eq!(lines, [Text::new("Only One Line")]);
}
