//! Writes a payment mandate in the payment means. Ported from `Write/PaymentMandateTest.php`.
//!
//! The PHP test builds a `PaymentMeans` without a code and lets the writer
//! emit an empty one. A code is mandatory in UBL, so `PaymentMeans::new` asks
//! for it and this test uses 59 (SEPA direct debit). Only the UBL 2.1 schemas
//! are available, so the PHP validation against 2.2 runs against 2.1.

mod common;

use common::{assert_schema_valid, simple_invoice};
use ubl_invoice::Document;
use ubl_invoice::cac::{FinancialAccount, PaymentMandate, PaymentMeans};
use ubl_invoice::documents::Invoice;

fn invoice_with_mandate() -> Invoice {
    let mandate = PaymentMandate::new()
        .with_id("12345")
        .with_payer_financial_account(FinancialAccount::new().with_id("DE94201202005884225336"));
    simple_invoice()
        .with_ubl_version_id("2.2")
        .with_copy_indicator(false)
        .with_payment_means(PaymentMeans::new("59").with_payment_mandate(mandate))
}

#[test]
fn invoice_with_payment_mandate_is_schema_valid() {
    let xml = invoice_with_mandate().to_xml();

    assert_schema_valid(&xml, "Invoice");
}

#[test]
fn payment_mandate_writes_its_id() {
    let xml = invoice_with_mandate().to_xml();

    assert!(
        xml.contains("<cac:PaymentMandate>\n      <cbc:ID>12345</cbc:ID>"),
        "{xml}"
    );
}

#[test]
fn payment_mandate_writes_the_payer_financial_account() {
    let xml = invoice_with_mandate().to_xml();

    assert!(
        xml.contains(
            "<cac:PayerFinancialAccount>\n        <cbc:ID>DE94201202005884225336</cbc:ID>"
        ),
        "{xml}"
    );
}
