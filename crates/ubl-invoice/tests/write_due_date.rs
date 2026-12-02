//! Writes the due date of an invoice. Ported from `Write/DueDateTest.php`.
//!
//! Only the UBL 2.1 schemas are available, and every element used here exists
//! in both 2.1 and 2.2, so the PHP validation against 2.2 runs against 2.1.

mod common;

use common::{assert_schema_valid, date, simple_invoice};
use ubl_invoice::Document;
use ubl_invoice::documents::Invoice;

fn invoice_with_due_date() -> Invoice {
    simple_invoice()
        .with_ubl_version_id("2.2")
        .with_copy_indicator(false)
        .with_invoice_type_code("380")
        .with_due_date(date(2026, 11, 15))
}

#[test]
fn invoice_with_due_date_is_schema_valid() {
    let xml = invoice_with_due_date().to_xml();

    assert_schema_valid(&xml, "Invoice");
}

#[test]
fn invoice_writes_due_date_when_set() {
    let xml = invoice_with_due_date().to_xml();

    assert!(
        xml.contains("<cbc:DueDate>2026-11-15</cbc:DueDate>"),
        "{xml}"
    );
}

#[test]
fn invoice_omits_due_date_when_not_set() {
    let xml = simple_invoice().to_xml();

    assert!(!xml.contains("DueDate"), "{xml}");
}
