//! Reads `cac:TaxTotal` with its subtotals. Ported from `Read/TaxTotalTest.php`.

mod common;

use common::{ZERO_TAX_AND_TOTAL, eur, invoice_xml, numeric};
use ubl_invoice::Document;
use ubl_invoice::cac::TaxSubtotal;
use ubl_invoice::documents::Invoice;
use ubl_invoice::types::Identifier;

const TAX_TOTAL: &str = r#"
    <cac:TaxTotal>
        <cbc:TaxAmount currencyID="EUR">20.79</cbc:TaxAmount>
        <cac:TaxSubtotal>
            <cbc:TaxableAmount currencyID="EUR">99.00</cbc:TaxableAmount>
            <cbc:TaxAmount currencyID="EUR">20.79</cbc:TaxAmount>
            <cac:TaxCategory>
                <cbc:ID>S</cbc:ID>
                <cbc:Name>03</cbc:Name>
                <cbc:Percent>21</cbc:Percent>
                <cac:TaxScheme><cbc:ID>VAT</cbc:ID></cac:TaxScheme>
            </cac:TaxCategory>
        </cac:TaxSubtotal>
    </cac:TaxTotal>
    <cac:LegalMonetaryTotal>
        <cbc:LineExtensionAmount currencyID="EUR">99.00</cbc:LineExtensionAmount>
        <cbc:TaxExclusiveAmount currencyID="EUR">99.00</cbc:TaxExclusiveAmount>
        <cbc:TaxInclusiveAmount currencyID="EUR">119.79</cbc:TaxInclusiveAmount>
        <cbc:AllowanceTotalAmount currencyID="EUR">0.00</cbc:AllowanceTotalAmount>
        <cbc:ChargeTotalAmount currencyID="EUR">0.00</cbc:ChargeTotalAmount>
        <cbc:PrepaidAmount currencyID="EUR">0.00</cbc:PrepaidAmount>
        <cbc:PayableAmount currencyID="EUR">119.79</cbc:PayableAmount>
    </cac:LegalMonetaryTotal>"#;

fn invoice() -> Invoice {
    let xml = invoice_xml("", "").replace(ZERO_TAX_AND_TOTAL, TAX_TOTAL);
    Invoice::from_xml(&xml).expect("the invoice is readable")
}

fn first_subtotal(invoice: &Invoice) -> &TaxSubtotal {
    &invoice.tax_total[0].tax_subtotal[0]
}

#[test]
fn invoice_reads_a_single_tax_total() {
    let invoice = invoice();

    assert_eq!(invoice.tax_total.len(), 1);
}

#[test]
fn tax_total_reads_its_tax_amount() {
    let invoice = invoice();

    assert_eq!(invoice.tax_total[0].tax_amount, eur(2079, 2));
}

#[test]
fn tax_total_reads_its_subtotals() {
    let invoice = invoice();

    assert_eq!(invoice.tax_total[0].tax_subtotal.len(), 1);
}

#[test]
fn tax_subtotal_reads_its_taxable_amount() {
    let invoice = invoice();

    assert_eq!(first_subtotal(&invoice).taxable_amount, Some(eur(9900, 2)));
}

#[test]
fn tax_subtotal_reads_its_tax_amount() {
    let invoice = invoice();

    assert_eq!(first_subtotal(&invoice).tax_amount, eur(2079, 2));
}

#[test]
fn tax_category_reads_its_id() {
    let invoice = invoice();

    assert_eq!(
        first_subtotal(&invoice).tax_category.id,
        Some(Identifier::new("S"))
    );
}

#[test]
fn tax_category_reads_its_percent() {
    let invoice = invoice();

    assert_eq!(
        first_subtotal(&invoice).tax_category.percent,
        Some(numeric(21))
    );
}
