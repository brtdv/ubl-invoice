//! Writes a UBL extension with Croatian fiscal data. Ported from `Write/ExtensionTest.php`.
//!
//! Not ported: the PHP test puts `xmlns:cct`, `xmlns:p3` and `xmlns:xsi`
//! attributes on the `ext:UBLExtension` element. `UblExtension` has no
//! attributes, and nothing in the content uses those prefixes.

mod common;

use common::{assert_schema_valid, rich_invoice};
use ubl_invoice::documents::Invoice;
use ubl_invoice::ext::UblExtension;
use ubl_invoice::{Document, WriteOptions};

const HR_NAMESPACE: &str = "urn:mfin.gov.hr:schema:xsd:HRExtensionAggregateComponents-1";

const HR_CONTENT: &str = r#"<hrextac:HRFISK20Data>
  <hrextac:HRTaxTotal>
    <cbc:TaxAmount currencyID="EUR">2.5</cbc:TaxAmount>
    <hrextac:HRTaxSubtotal>
      <cbc:TaxableAmount currencyID="EUR">10</cbc:TaxableAmount>
      <cbc:TaxAmount currencyID="EUR">2.5</cbc:TaxAmount>
      <hrextac:HRTaxCategory>
        <cbc:ID>S</cbc:ID>
        <cbc:Name>HR:PDV25</cbc:Name>
        <cbc:Percent>25</cbc:Percent>
        <hrextac:HRTaxScheme><cbc:ID>VAT</cbc:ID></hrextac:HRTaxScheme>
      </hrextac:HRTaxCategory>
    </hrextac:HRTaxSubtotal>
  </hrextac:HRTaxTotal>
  <hrextac:HRLegalMonetaryTotal>
    <cbc:TaxExclusiveAmount currencyID="EUR">10</cbc:TaxExclusiveAmount>
    <hrextac:OutOfScopeOfVATAmount currencyID="EUR">0</hrextac:OutOfScopeOfVATAmount>
  </hrextac:HRLegalMonetaryTotal>
</hrextac:HRFISK20Data>"#;

fn options() -> WriteOptions {
    WriteOptions::default().namespace("hrextac", HR_NAMESPACE)
}

fn invoice_xml_with_extension() -> String {
    let invoice: Invoice = rich_invoice().with_ubl_extension(UblExtension::new(HR_CONTENT));
    invoice.to_xml_with(&options())
}

#[test]
fn invoice_with_extension_is_schema_valid() {
    let xml = invoice_xml_with_extension();

    assert_schema_valid(&xml, "Invoice");
}

#[test]
fn invoice_with_extension_declares_the_ext_namespace() {
    let xml = invoice_xml_with_extension();

    assert!(
        xml.contains(r#"xmlns:ext="urn:oasis:names:specification:ubl:schema:xsd:CommonExtensionComponents-2""#),
        "{xml}"
    );
}

#[test]
fn invoice_with_extension_declares_the_namespace_of_the_content_prefix() {
    let xml = invoice_xml_with_extension();

    assert!(
        xml.contains(&format!(r#"xmlns:hrextac="{HR_NAMESPACE}""#)),
        "{xml}"
    );
}

#[test]
fn invoice_writes_the_extension_content_under_ext_extension_content() {
    let xml = invoice_xml_with_extension();

    assert!(
        xml.contains("<ext:ExtensionContent>\n        <hrextac:HRFISK20Data>"),
        "{xml}"
    );
}

#[test]
fn invoice_without_extensions_does_not_declare_the_ext_namespace() {
    let xml = rich_invoice().to_xml();

    assert!(!xml.contains("xmlns:ext"), "{xml}");
}
