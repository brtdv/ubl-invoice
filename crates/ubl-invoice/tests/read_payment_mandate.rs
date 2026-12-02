//! Reads `cac:PaymentMandate` inside payment means. Ported from `Read/PaymentMandateTest.php`.

mod common;

use common::invoice_xml;
use ubl_invoice::Document;
use ubl_invoice::cac::PaymentMandate;
use ubl_invoice::documents::Invoice;
use ubl_invoice::types::Identifier;

const PAYMENT_MEANS: &str = r#"
    <cac:PaymentMeans>
        <cbc:PaymentMeansCode listID="UN/ECE 4461" listName="Payment Means" listURI="http://docs.oasis-open.org/ubl/os-UBL-2.0-update/cl/gc/default/PaymentMeansCode-2.0.gc">1</cbc:PaymentMeansCode>
        <cac:PaymentMandate>
            <cbc:ID>12345</cbc:ID>
            <cac:PayerFinancialAccount><cbc:ID>DE94201202005884225336</cbc:ID></cac:PayerFinancialAccount>
        </cac:PaymentMandate>
    </cac:PaymentMeans>"#;

fn invoice() -> Invoice {
    Invoice::from_xml(&invoice_xml("", PAYMENT_MEANS)).expect("the invoice is readable")
}

fn mandate(invoice: &Invoice) -> &PaymentMandate {
    invoice.payment_means[0]
        .payment_mandate
        .as_deref()
        .expect("the payment means has a mandate")
}

#[test]
fn invoice_reads_its_payment_means() {
    let invoice = invoice();

    assert_eq!(invoice.payment_means.len(), 1);
}

#[test]
fn payment_means_reads_the_attributes_of_its_code() {
    let invoice = invoice();

    let code = &invoice.payment_means[0].payment_means_code;

    assert_eq!(
        (
            code.value.as_str(),
            code.list_id.as_deref(),
            code.list_name.as_deref()
        ),
        ("1", Some("UN/ECE 4461"), Some("Payment Means"))
    );
}

#[test]
fn payment_mandate_reads_its_id() {
    let invoice = invoice();

    assert_eq!(mandate(&invoice).id, Some(Identifier::new("12345")));
}

#[test]
fn payment_mandate_reads_the_id_of_its_payer_financial_account() {
    let invoice = invoice();

    let account = mandate(&invoice)
        .payer_financial_account
        .as_deref()
        .expect("the mandate has a payer account");

    assert_eq!(account.id, Some(Identifier::new("DE94201202005884225336")));
}
