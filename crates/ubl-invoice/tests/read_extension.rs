//! Reads `ext:UBLExtensions` of an invoice and writes them back. Ported from `Read/ExtensionTest.php`.
//!
//! Not ported: the attributes of `ext:UBLExtension` (`id="hr-fisk"` in the PHP
//! test) and of `ext:ExtensionContent`. The UBL schema defines none, so
//! `UblExtension` does not keep any and they are dropped when reading.

mod common;

use common::{eur, fixture, rich_invoice};
use ubl_invoice::documents::Invoice;
use ubl_invoice::ext::UblExtension;
use ubl_invoice::types::{Identifier, Text};
use ubl_invoice::{Document, WriteOptions};

const HR_NAMESPACE: &str = "urn:mfin.gov.hr:schema:xsd:HRExtensionAggregateComponents-1";

const INVOICE_WITH_EXTENSIONS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Invoice xmlns="urn:oasis:names:specification:ubl:schema:xsd:Invoice-2"
         xmlns:cac="urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2"
         xmlns:cbc="urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2"
         xmlns:ext="urn:oasis:names:specification:ubl:schema:xsd:CommonExtensionComponents-2"
         xmlns:hrextac="urn:mfin.gov.hr:schema:xsd:HRExtensionAggregateComponents-1">
    <ext:UBLExtensions>
        <ext:UBLExtension>
            <ext:ExtensionContent>
                <hrextac:HRFISK20Data>
                    <hrextac:HRLegalMonetaryTotal>
                        <cbc:TaxExclusiveAmount currencyID="EUR">100.00</cbc:TaxExclusiveAmount>
                        <hrextac:OutOfScopeOfVATAmount currencyID="EUR">0.00</hrextac:OutOfScopeOfVATAmount>
                    </hrextac:HRLegalMonetaryTotal>
                </hrextac:HRFISK20Data>
            </ext:ExtensionContent>
        </ext:UBLExtension>
        <ext:UBLExtension>
            <ext:ExtensionContent>
                <hrextac:Other>second</hrextac:Other>
            </ext:ExtensionContent>
        </ext:UBLExtension>
    </ext:UBLExtensions>
    <cbc:UBLVersionID>2.1</cbc:UBLVersionID>
    <cbc:ID>INV-123</cbc:ID>
    <cbc:IssueDate>2024-01-01</cbc:IssueDate>
    <cbc:DocumentCurrencyCode>EUR</cbc:DocumentCurrencyCode>
    <cac:AccountingSupplierParty><cac:Party><cac:PartyName><cbc:Name>Supplier</cbc:Name></cac:PartyName></cac:Party></cac:AccountingSupplierParty>
    <cac:AccountingCustomerParty><cac:Party><cac:PartyName><cbc:Name>Customer</cbc:Name></cac:PartyName></cac:Party></cac:AccountingCustomerParty>
    <cac:TaxTotal><cbc:TaxAmount currencyID="EUR">25.00</cbc:TaxAmount></cac:TaxTotal>
    <cac:LegalMonetaryTotal><cbc:PayableAmount currencyID="EUR">125.00</cbc:PayableAmount></cac:LegalMonetaryTotal>
    <cac:InvoiceLine>
        <cbc:ID>1</cbc:ID>
        <cbc:LineExtensionAmount currencyID="EUR">100.00</cbc:LineExtensionAmount>
        <cac:Item><cbc:Name>Product</cbc:Name></cac:Item>
    </cac:InvoiceLine>
</Invoice>"#;

const FISCAL_DATA: &str = r#"<hrextac:HRFISK20Data><hrextac:HRLegalMonetaryTotal><cbc:TaxExclusiveAmount currencyID="EUR">10</cbc:TaxExclusiveAmount></hrextac:HRLegalMonetaryTotal></hrextac:HRFISK20Data>"#;

fn invoice_with_extensions() -> Invoice {
    Invoice::from_xml(INVOICE_WITH_EXTENSIONS).expect("the invoice is readable")
}

fn write_with_extension(extension: UblExtension) -> String {
    rich_invoice()
        .with_ubl_extension(extension)
        .to_xml_with(&WriteOptions::default().namespace("hrextac", HR_NAMESPACE))
}

#[test]
fn invoice_with_extensions_still_reads_its_id() {
    let invoice = invoice_with_extensions();

    assert_eq!(invoice.id, Identifier::new("INV-123"));
}

#[test]
fn invoice_with_extensions_still_reads_its_issue_date() {
    let invoice = invoice_with_extensions();

    assert_eq!(invoice.issue_date, common::date(2024, 1, 1));
}

#[test]
fn invoice_with_extensions_still_reads_its_supplier_name() {
    let invoice = invoice_with_extensions();

    let supplier = invoice
        .accounting_supplier_party
        .party
        .as_ref()
        .expect("the supplier has a party");

    assert_eq!(supplier.party_name[0].name, Text::new("Supplier"));
}

#[test]
fn invoice_with_extensions_still_reads_its_payable_amount() {
    let invoice = invoice_with_extensions();

    assert_eq!(invoice.legal_monetary_total.payable_amount, eur(12500, 2));
}

#[test]
fn invoice_reads_every_extension() {
    let invoice = invoice_with_extensions();

    assert_eq!(invoice.ubl_extensions.len(), 2);
}

#[test]
fn extension_content_starts_with_the_first_element_of_the_content() {
    let invoice = invoice_with_extensions();

    assert!(
        invoice.ubl_extensions[0]
            .content
            .starts_with("<hrextac:HRFISK20Data>")
    );
}

#[test]
fn extension_content_keeps_nested_elements_with_their_attributes() {
    let invoice = invoice_with_extensions();

    assert!(
        invoice.ubl_extensions[0].content.contains(
            r#"<cbc:TaxExclusiveAmount currencyID="EUR">100.00</cbc:TaxExclusiveAmount>"#
        ),
        "{}",
        invoice.ubl_extensions[0].content
    );
}

#[test]
fn second_extension_reads_its_own_content() {
    let invoice = invoice_with_extensions();

    assert_eq!(
        invoice.ubl_extensions[1].content,
        "<hrextac:Other>second</hrextac:Other>"
    );
}

#[test]
fn invoice_without_extensions_reads_an_empty_list() {
    let invoice =
        Invoice::from_xml(&fixture("ubl-invoice-simple.xml")).expect("the fixture is readable");

    assert_eq!(invoice.ubl_extensions, []);
}

#[test]
fn written_extension_is_read_back_with_its_content() {
    let written = write_with_extension(UblExtension::new(FISCAL_DATA));

    let invoice = Invoice::from_xml(&written).expect("a written invoice can be read");

    assert_eq!(invoice.ubl_extensions, [UblExtension::new(FISCAL_DATA)]);
}

#[test]
fn written_extension_still_has_the_invoice_id_after_reading() {
    let written = write_with_extension(UblExtension::new(FISCAL_DATA));

    let invoice = Invoice::from_xml(&written).expect("a written invoice can be read");

    assert_eq!(invoice.id, Identifier::new("1234"));
}

#[test]
fn extension_is_written_identically_after_a_read_and_write_round_trip() {
    let written = write_with_extension(UblExtension::new(FISCAL_DATA));
    let read_extension = Invoice::from_xml(&written)
        .expect("a written invoice can be read")
        .ubl_extensions
        .remove(0);

    let rewritten = write_with_extension(read_extension);

    assert_eq!(rewritten, written);
}
