//! Reading the optional issue time of an invoice.
//!
//! Ported from `tests/Read/IssueTimeTest.php` of the PHP library.

mod common;

use common::{invoice_xml, time};
use ubl_invoice::Document;
use ubl_invoice::documents::Invoice;

#[test]
fn invoice_reads_the_issue_time_when_present() {
    let xml = invoice_xml("<cbc:IssueTime>14:30:00</cbc:IssueTime>", "");

    let invoice = Invoice::from_xml(&xml).expect("the invoice is valid");

    assert_eq!(
        invoice.issue_time.map(|issue_time| issue_time.time),
        Some(time(14, 30, 0))
    );
}

#[test]
fn invoice_has_no_issue_time_when_the_element_is_absent() {
    let xml = invoice_xml("", "");

    let invoice = Invoice::from_xml(&xml).expect("the invoice is valid");

    assert_eq!(invoice.issue_time, None);
}
