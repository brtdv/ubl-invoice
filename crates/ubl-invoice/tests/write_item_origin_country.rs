//! Writes the origin country of an item. Ported from `Write/ItemOriginCountryTest.php`.

mod common;

use common::{assert_schema_valid, invoice_line_for, product, simple_invoice};
use ubl_invoice::Document;
use ubl_invoice::cac::Country;
use ubl_invoice::documents::Invoice;

fn invoice_with_item_from_china() -> Invoice {
    let item = product().with_origin_country(Country::new().with_identification_code("CN"));
    let mut invoice = simple_invoice();
    invoice.invoice_line = vec![invoice_line_for("1", item)];
    invoice
}

#[test]
fn invoice_with_item_origin_country_is_schema_valid() {
    let xml = invoice_with_item_from_china().to_xml();

    assert_schema_valid(&xml, "Invoice");
}

#[test]
fn item_writes_an_origin_country_element() {
    let xml = invoice_with_item_from_china().to_xml();

    assert!(xml.contains("<cac:OriginCountry>"), "{xml}");
}

#[test]
fn item_writes_the_identification_code_of_its_origin_country() {
    let xml = invoice_with_item_from_china().to_xml();

    assert!(
        xml.contains("<cbc:IdentificationCode>CN</cbc:IdentificationCode>"),
        "{xml}"
    );
}
