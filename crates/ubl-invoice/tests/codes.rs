//! Behaviour of the generated code list enums.

use ubl_invoice::cac::{PaymentMeans, TaxCategory, TaxScheme};
use ubl_invoice::codes::{
    CountryCode, CurrencyCode, ElectronicAddressScheme, InvoiceTypeCode, PaymentMeansCode,
    TaxCategoryCode, UnitCode, VatExemptionReasonCode,
};
use ubl_invoice::types::{Code, Identifier};

#[test]
fn every_unit_code_round_trips_through_from_str() {
    for unit in UnitCode::ALL {
        assert_eq!(unit.as_str().parse::<UnitCode>(), Ok(*unit));
    }
}

#[test]
fn display_writes_the_code() {
    assert_eq!(
        VatExemptionReasonCode::Eu132_1a.to_string(),
        "VATEX-EU-132-1A"
    );
}

#[test]
fn name_returns_the_name_from_the_list() {
    assert_eq!(UnitCode::Hour.name(), "hour");
}

#[test]
fn a_variant_converts_into_a_code() {
    assert_eq!(
        Code::from(InvoiceTypeCode::CommercialInvoice),
        Code::new("380")
    );
}

#[test]
fn a_variant_converts_into_an_identifier() {
    assert_eq!(
        Identifier::from(ElectronicAddressScheme::BelgianEnterpriseNumber),
        Identifier::new("0208")
    );
}

#[test]
fn a_tax_category_takes_a_variant_as_its_id() {
    let category =
        TaxCategory::new(TaxScheme::new().with_id("VAT")).with_id(TaxCategoryCode::StandardRate);
    assert_eq!(category.id, Some(Identifier::new("S")));
}

#[test]
fn payment_means_take_a_variant_as_their_code() {
    let means = PaymentMeans::new(PaymentMeansCode::SepaCreditTransfer);
    assert_eq!(means.payment_means_code, Code::new("58"));
}

#[test]
fn from_str_rejects_an_unknown_code() {
    let error = "XX".parse::<CurrencyCode>().unwrap_err();
    assert_eq!((error.list(), error.code()), ("CurrencyCode", "XX"));
}

#[test]
fn from_str_is_case_sensitive() {
    assert!("eur".parse::<CurrencyCode>().is_err());
}

#[test]
fn all_contains_a_known_code() {
    assert!(CountryCode::ALL.contains(&CountryCode::Be));
}

#[test]
fn all_lists_every_code_once() {
    assert_eq!(UnitCode::ALL.len(), 2162);
}
