//! Reads `cac:AdditionalItemProperty` of an item. Ported from `Read/ItemAdditionalItemPropertyTest.php`.

mod common;

use common::{SIMPLE_INVOICE_LINE, invoice_xml};
use ubl_invoice::Document;
use ubl_invoice::documents::Invoice;
use ubl_invoice::types::Text;

fn invoice_with_color_property() -> Invoice {
    let line = SIMPLE_INVOICE_LINE.replace(
        "<cac:Item><cbc:Name>Product</cbc:Name></cac:Item>",
        "<cac:Item><cbc:Name>Test Product</cbc:Name><cac:AdditionalItemProperty><cbc:Name>Color</cbc:Name><cbc:Value>Blue</cbc:Value></cac:AdditionalItemProperty></cac:Item>",
    );
    let xml = invoice_xml("", "").replace(SIMPLE_INVOICE_LINE, &line);
    Invoice::from_xml(&xml).expect("the invoice is readable")
}

#[test]
fn item_reads_its_additional_item_properties() {
    let invoice = invoice_with_color_property();

    assert_eq!(
        invoice.invoice_line[0].item.additional_item_property.len(),
        1
    );
}

#[test]
fn additional_item_property_reads_its_name() {
    let invoice = invoice_with_color_property();

    assert_eq!(
        invoice.invoice_line[0].item.additional_item_property[0].name,
        Text::new("Color")
    );
}

#[test]
fn additional_item_property_reads_its_value() {
    let invoice = invoice_with_color_property();

    assert_eq!(
        invoice.invoice_line[0].item.additional_item_property[0].value,
        Some(Text::new("Blue"))
    );
}
