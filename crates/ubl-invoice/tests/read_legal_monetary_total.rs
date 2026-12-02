//! Reads the amounts of `cac:LegalMonetaryTotal`. Ported from `Read/LegalMonetaryTotalTest.php`.

mod common;

use common::{ZERO_TAX_AND_TOTAL, eur, invoice_xml};
use ubl_invoice::Document;
use ubl_invoice::documents::Invoice;

const ROUNDED_TOTAL: &str = r#"
    <cac:TaxTotal><cbc:TaxAmount currencyID="EUR">21.00</cbc:TaxAmount></cac:TaxTotal>
    <cac:LegalMonetaryTotal>
        <cbc:LineExtensionAmount currencyID="EUR">100.00</cbc:LineExtensionAmount>
        <cbc:TaxExclusiveAmount currencyID="EUR">100.00</cbc:TaxExclusiveAmount>
        <cbc:TaxInclusiveAmount currencyID="EUR">121.00</cbc:TaxInclusiveAmount>
        <cbc:PayableRoundingAmount currencyID="EUR">0.05</cbc:PayableRoundingAmount>
        <cbc:PayableAmount currencyID="EUR">121.05</cbc:PayableAmount>
    </cac:LegalMonetaryTotal>"#;

fn invoice_with_rounding() -> Invoice {
    let xml = invoice_xml("", "").replace(ZERO_TAX_AND_TOTAL, ROUNDED_TOTAL);
    Invoice::from_xml(&xml).expect("the invoice is readable")
}

#[test]
fn monetary_total_reads_the_payable_rounding_amount_from_its_own_element() {
    let invoice = invoice_with_rounding();

    assert_eq!(
        invoice.legal_monetary_total.payable_rounding_amount,
        Some(eur(5, 2))
    );
}

#[test]
fn monetary_total_reads_the_payable_amount() {
    let invoice = invoice_with_rounding();

    assert_eq!(invoice.legal_monetary_total.payable_amount, eur(12105, 2));
}

#[test]
fn monetary_total_reads_the_tax_inclusive_amount() {
    let invoice = invoice_with_rounding();

    assert_eq!(
        invoice.legal_monetary_total.tax_inclusive_amount,
        Some(eur(12100, 2))
    );
}
