//! Writes several payment means and a commodity classification. Ported from
//! `Write/MultiplePaymentMeansTest.php`.

mod common;

use common::{assert_schema_valid, date, product, rich_invoice};
use ubl_invoice::Document;
use ubl_invoice::cac::{CommodityClassification, FinancialAccount, PaymentMeans};
use ubl_invoice::documents::Invoice;
use ubl_invoice::types::Code;

fn payment_means(iban: &str) -> PaymentMeans {
    PaymentMeans::new("31")
        .with_payment_due_date(date(2026, 11, 15))
        .with_payee_financial_account(FinancialAccount::new().with_id(iban))
}

fn invoice_with_two_payment_means() -> Invoice {
    let classification = Code {
        list_id: Some("urn:ean.ucc:eanucc:2:2".to_owned()),
        list_version_id: Some("16".to_owned()),
        ..Code::new("123456")
    };
    let item = product().with_commodity_classification(
        CommodityClassification::new().with_item_classification_code(classification),
    );
    let mut invoice = rich_invoice()
        .with_payment_means(payment_means("RO123456789012345"))
        .with_payment_means(payment_means("RO544456789067890"));
    *invoice.invoice_line[0].item = item;
    invoice
}

#[test]
fn invoice_with_two_payment_means_is_schema_valid() {
    let xml = invoice_with_two_payment_means().to_xml();

    assert_schema_valid(&xml, "Invoice");
}

#[test]
fn invoice_writes_one_element_per_payment_means() {
    let xml = invoice_with_two_payment_means().to_xml();

    assert_eq!(xml.matches("<cac:PaymentMeans>").count(), 2, "{xml}");
}

#[test]
fn invoice_writes_the_list_attributes_of_an_item_classification_code() {
    let xml = invoice_with_two_payment_means().to_xml();

    assert!(
        xml.contains(r#"<cbc:ItemClassificationCode listID="urn:ean.ucc:eanucc:2:2" listVersionID="16">123456</cbc:ItemClassificationCode>"#),
        "{xml}"
    );
}
