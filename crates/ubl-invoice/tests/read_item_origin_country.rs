//! Reads the origin country of an item. Ported from `Read/ItemOriginCountryTest.php`.

mod common;

use common::{SIMPLE_INVOICE_LINE, invoice_xml};
use ubl_invoice::Document;
use ubl_invoice::documents::Invoice;
use ubl_invoice::types::Code;

fn invoice_with_item(item: &str) -> Invoice {
    let line =
        SIMPLE_INVOICE_LINE.replace("<cac:Item><cbc:Name>Product</cbc:Name></cac:Item>", item);
    let xml = invoice_xml("", "").replace(SIMPLE_INVOICE_LINE, &line);
    Invoice::from_xml(&xml).expect("the invoice is readable")
}

#[test]
fn item_reads_its_origin_country_code() {
    let invoice = invoice_with_item(
        "<cac:Item><cbc:Name>Test Product</cbc:Name><cac:OriginCountry><cbc:IdentificationCode>CN</cbc:IdentificationCode></cac:OriginCountry></cac:Item>",
    );

    let country = invoice.invoice_line[0]
        .item
        .origin_country
        .as_deref()
        .expect("the item has an origin country");

    assert_eq!(country.identification_code, Some(Code::new("CN")));
}

#[test]
fn item_without_origin_country_reads_none() {
    let invoice = invoice_with_item("<cac:Item><cbc:Name>Test Product</cbc:Name></cac:Item>");

    assert!(invoice.invoice_line[0].item.origin_country.is_none());
}
