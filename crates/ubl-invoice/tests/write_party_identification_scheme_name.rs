//! Writes the scheme name of a party identification. Ported from `Write/PartyIdentificationSchemeNameTest.php`.
//!
//! The PHP test sets a scheme name without a party identification id, which
//! the PHP writer drops silently. Here an identification carries both, so the
//! scheme name is asserted in the output. Only the UBL 2.1 schemas are
//! available, so the PHP validation against 2.2 runs against 2.1.

mod common;

use common::{assert_schema_valid, date, named_party, simple_invoice};
use ubl_invoice::Document;
use ubl_invoice::cac::{DocumentReference, PartyIdentification, Period, SupplierParty};
use ubl_invoice::documents::Invoice;
use ubl_invoice::types::Identifier;

fn invoice_with_scheme_name() -> Invoice {
    let identification = Identifier {
        scheme_name: Some("SomeScheme".to_owned()),
        ..Identifier::new("0123456789")
    };
    let supplier = SupplierParty::new().with_party(
        named_party("Supplier Company Name")
            .with_party_identification(PartyIdentification::new(identification)),
    );
    let mut invoice = simple_invoice()
        .with_ubl_version_id("2.2")
        .with_invoice_type_code("380")
        .with_due_date(date(2026, 11, 1))
        .with_contract_document_reference(DocumentReference::new("123Test"))
        .with_buyer_reference("SomeReference")
        .with_invoice_period(
            Period::new()
                .with_start_date(date(2026, 10, 1))
                .with_end_date(date(2026, 11, 1)),
        );
    invoice.accounting_supplier_party = Box::new(supplier);
    invoice
}

#[test]
fn invoice_with_party_identification_scheme_name_is_schema_valid() {
    let xml = invoice_with_scheme_name().to_xml();

    assert_schema_valid(&xml, "Invoice");
}

#[test]
fn party_identification_writes_its_scheme_name_attribute() {
    let xml = invoice_with_scheme_name().to_xml();

    assert!(
        xml.contains(r#"<cbc:ID schemeName="SomeScheme">0123456789</cbc:ID>"#),
        "{xml}"
    );
}
