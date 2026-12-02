//! Builds a Peppol BIS Billing 3.0 invoice and checks it against the official
//! EN 16931 and Peppol rules, the way an access point would.
//!
//! This doubles as a worked example of a complete, valid invoice.

mod common;

use common::{assert_schema_valid, date};
use rust_decimal::Decimal;
use ubl_invoice::Document;
use ubl_invoice::cac::{
    Address, Country, CustomerParty, FinancialAccount, InvoiceLine, Item, MonetaryTotal, Party,
    PartyLegalEntity, PartyName, PartyTaxScheme, PaymentMeans, Price, SupplierParty, TaxCategory,
    TaxScheme, TaxSubtotal, TaxTotal,
};
use ubl_invoice::codes::{
    CountryCode, CurrencyCode, ElectronicAddressScheme, InvoiceTypeCode, PaymentMeansCode,
    TaxCategoryCode, UnitCode,
};
use ubl_invoice::documents::Invoice;
use ubl_invoice::types::{Amount, Identifier, Quantity};
use ubl_validator::{Report, Validator};

/// The customisation that marks a document as Peppol BIS Billing 3.0.
const PEPPOL_CUSTOMIZATION: &str =
    "urn:cen.eu:en16931:2017#compliant#urn:fdc:peppol.eu:2017:poacc:billing:3.0";
const PEPPOL_PROFILE: &str = "urn:fdc:peppol.eu:2017:poacc:billing:01:1.0";

/// An amount in euro, written the way it appears on the invoice.
fn eur(amount: &str) -> Amount {
    let value: Decimal = amount.parse().expect("test amounts are decimal literals");
    Amount::new(value, CurrencyCode::Eur)
}

fn vat_scheme() -> TaxScheme {
    TaxScheme::new().with_id("VAT")
}

/// The Belgian standard rate, as tax category of a line or a subtotal.
fn standard_rate() -> TaxCategory {
    TaxCategory::new(vat_scheme())
        .with_id(TaxCategoryCode::StandardRate)
        .with_percent(21)
}

/// A Belgian company, identified by its enterprise number.
///
/// Peppol checks the number with a modulo 97 check digit (PEPPOL-COMMON-R043),
/// so the test data uses numbers for which that check holds.
fn belgian_party(name: &str, enterprise_number: &str) -> Party {
    let belgium = Country::new().with_identification_code(CountryCode::Be);
    let address = Address::new()
        .with_street_name("Korenmarkt 1")
        .with_city_name("Gent")
        .with_postal_zone("9000")
        .with_country(belgium);

    Party::new()
        .with_endpoint_id(Identifier::with_scheme(
            enterprise_number,
            ElectronicAddressScheme::BelgianEnterpriseNumber,
        ))
        .with_party_name(PartyName::new(name))
        .with_postal_address(address)
        .with_party_tax_scheme(
            PartyTaxScheme::new(vat_scheme()).with_company_id(format!("BE{enterprise_number}")),
        )
        .with_party_legal_entity(
            PartyLegalEntity::new()
                .with_registration_name(name)
                .with_company_id(Identifier::with_scheme(
                    enterprise_number,
                    ElectronicAddressScheme::BelgianEnterpriseNumber,
                )),
        )
}

/// One line: two hours of consulting at 50.00, 100.00 without VAT.
fn consulting_line() -> InvoiceLine {
    let item = Item::new()
        .with_name("Consulting")
        .with_classified_tax_category(standard_rate());

    InvoiceLine::new("1", eur("100.00"), item)
        .with_invoiced_quantity(Quantity::with_unit(2, UnitCode::Hour))
        .with_price(Price::new(eur("50.00")))
}

/// A complete invoice of 100.00 plus 21% VAT.
fn peppol_invoice() -> Invoice {
    let supplier = SupplierParty::new().with_party(belgian_party("Supplier BV", "0123456749"));
    let customer = CustomerParty::new().with_party(belgian_party("Customer NV", "0987654394"));

    let totals = MonetaryTotal::new(eur("121.00"))
        .with_line_extension_amount(eur("100.00"))
        .with_tax_exclusive_amount(eur("100.00"))
        .with_tax_inclusive_amount(eur("121.00"));
    let tax_total = TaxTotal::new(eur("21.00")).with_tax_subtotal(
        TaxSubtotal::new(eur("21.00"), standard_rate()).with_taxable_amount(eur("100.00")),
    );
    let payment = PaymentMeans::new(PaymentMeansCode::CreditTransfer)
        .with_payment_id("INV-2026-001")
        .with_payee_financial_account(FinancialAccount::new().with_id("BE68539007547034"));

    Invoice::new(
        "INV-2026-001",
        date(2026, 3, 9),
        supplier,
        customer,
        totals,
        vec![consulting_line()],
    )
    .with_customization_id(PEPPOL_CUSTOMIZATION)
    .with_profile_id(PEPPOL_PROFILE)
    .with_due_date(date(2026, 4, 8))
    .with_invoice_type_code(InvoiceTypeCode::CommercialInvoice)
    .with_document_currency_code(CurrencyCode::Eur)
    .with_buyer_reference("PO-4711")
    .with_payment_means(payment)
    .with_tax_total(tax_total)
}

fn validate(invoice: &Invoice) -> Report {
    Validator::peppol_bis_billing()
        .expect("the embedded rule sets compile")
        .validate(&invoice.to_xml())
        .expect("the written invoice is well-formed")
}

/// Renders the fatal findings for an assertion message.
fn fatals(report: &Report) -> String {
    let mut lines: Vec<String> = report.fatals().map(ToString::to_string).collect();
    lines.extend(report.evaluation_errors.iter().map(ToString::to_string));
    lines.join("\n")
}

#[test]
fn complete_invoice_is_schema_valid() {
    assert_schema_valid(&peppol_invoice().to_xml(), "Invoice");
}

#[test]
fn complete_invoice_passes_the_peppol_rules() {
    let report = validate(&peppol_invoice());

    assert!(
        report.is_valid(),
        "the invoice breaks rules:\n{}",
        fatals(&report)
    );
}

#[test]
fn invoice_breaks_the_total_rule_when_the_line_sum_is_off() {
    let mut invoice = peppol_invoice();
    invoice.legal_monetary_total.line_extension_amount = Some(eur("90.00"));

    let report = validate(&invoice);

    assert!(
        report.breaks("BR-CO-10"),
        "expected BR-CO-10 (sum of line amounts), got:\n{}",
        fatals(&report)
    );
}

#[test]
fn invoice_breaks_the_buyer_reference_rule_when_it_has_none() {
    let mut invoice = peppol_invoice();
    invoice.buyer_reference = None;

    let report = validate(&invoice);

    assert!(
        report.breaks("PEPPOL-EN16931-R003"),
        "expected PEPPOL-EN16931-R003 (buyer reference or order reference), got:\n{}",
        fatals(&report)
    );
}
