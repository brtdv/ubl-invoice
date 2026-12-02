//! Writes a plain UBL 2.1 invoice. Ported from `Write/SimpleInvoiceTest.php`.

mod common;

use common::{assert_schema_valid, rich_invoice};
use ubl_invoice::Document;

#[test]
fn invoice_with_parties_lines_and_totals_is_schema_valid() {
    let xml = rich_invoice().to_xml();

    assert_schema_valid(&xml, "Invoice");
}

#[test]
fn invoice_writes_the_copy_indicator_when_it_is_false() {
    let xml = rich_invoice().to_xml();

    assert!(
        xml.contains("<cbc:CopyIndicator>false</cbc:CopyIndicator>"),
        "{xml}"
    );
}

#[test]
fn invoice_writes_the_order_line_reference_of_a_line() {
    let xml = rich_invoice().to_xml();

    assert!(xml.contains("<cbc:LineID>#ABC123</cbc:LineID>"), "{xml}");
}
