//! Reads `cac:PayeeParty` of an invoice. Ported from `Read/PayeePartyTest.php`.

mod common;

use common::invoice_xml;
use ubl_invoice::Document;
use ubl_invoice::cac::Party;
use ubl_invoice::documents::Invoice;
use ubl_invoice::types::{Identifier, Text};

const PAYEE_PARTY: &str = r#"
    <cac:PayeeParty>
        <cac:PartyIdentification><cbc:ID schemeID="GLN">098740918237</cbc:ID></cac:PartyIdentification>
        <cac:PartyName><cbc:Name>Ebeneser Scrooge Inc.</cbc:Name></cac:PartyName>
        <cac:PartyLegalEntity><cbc:CompanyID schemeID="UK:CH">6411982340</cbc:CompanyID></cac:PartyLegalEntity>
    </cac:PayeeParty>"#;

fn payee_party() -> Party {
    let invoice =
        Invoice::from_xml(&invoice_xml("", PAYEE_PARTY)).expect("the invoice is readable");
    *invoice.payee_party.expect("the invoice has a payee party")
}

#[test]
fn payee_party_reads_its_identification() {
    let party = payee_party();

    assert_eq!(
        party.party_identification[0].id,
        Identifier::with_scheme("098740918237", "GLN")
    );
}

#[test]
fn payee_party_reads_its_name() {
    let party = payee_party();

    assert_eq!(party.party_name[0].name, Text::new("Ebeneser Scrooge Inc."));
}

#[test]
fn payee_party_reads_the_company_id_of_its_legal_entity() {
    let party = payee_party();

    assert_eq!(
        party.party_legal_entity[0].company_id,
        Some(Identifier::with_scheme("6411982340", "UK:CH"))
    );
}

#[test]
fn invoice_without_payee_party_reads_none() {
    let invoice = Invoice::from_xml(&invoice_xml("", "")).expect("the invoice is readable");

    assert!(invoice.payee_party.is_none());
}
