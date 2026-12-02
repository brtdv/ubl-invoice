//! Builds a complete Peppol BIS Billing 3.0 invoice and prints it as XML.
//!
//! ```sh
//! cargo run --example peppol_invoice
//! ```
//!
//! The invoice is for two hours of consulting at 50.00 euro, 100.00 euro
//! without and 121.00 euro with 21% Belgian VAT. It passes the EN 16931 and
//! Peppol rules; `tests/peppol_rules.rs` checks a document like it.

use std::error::Error;

use chrono::NaiveDate;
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
use ubl_invoice::{Decimal, Document};

/// The customisation and profile that mark a document as Peppol BIS Billing 3.0.
const PEPPOL_CUSTOMIZATION: &str =
    "urn:cen.eu:en16931:2017#compliant#urn:fdc:peppol.eu:2017:poacc:billing:3.0";
const PEPPOL_PROFILE: &str = "urn:fdc:peppol.eu:2017:poacc:billing:01:1.0";

/// An amount in euro, written the way it appears on the invoice. The number
/// of decimals in the text is the number of decimals in the XML.
fn eur(amount: &str) -> Result<Amount, rust_decimal::Error> {
    Ok(Amount::new(amount.parse::<Decimal>()?, CurrencyCode::Eur))
}

fn vat_scheme() -> TaxScheme {
    TaxScheme::new().with_id("VAT")
}

/// The Belgian standard rate, used on the line and in the tax subtotal.
fn standard_rate() -> TaxCategory {
    TaxCategory::new(vat_scheme())
        .with_id(TaxCategoryCode::StandardRate)
        .with_percent(21)
}

/// A Belgian company, addressed on Peppol by its enterprise number.
///
/// Peppol checks that number with a modulo 97 check digit, so the two
/// numbers used below are ones for which the check holds.
fn belgian_party(name: &str, enterprise_number: &str) -> Party {
    let enterprise_id = || {
        Identifier::with_scheme(
            enterprise_number,
            ElectronicAddressScheme::BelgianEnterpriseNumber,
        )
    };
    let address = Address::new()
        .with_street_name("Korenmarkt 1")
        .with_city_name("Gent")
        .with_postal_zone("9000")
        .with_country(Country::new().with_identification_code(CountryCode::Be));

    Party::new()
        .with_endpoint_id(enterprise_id())
        .with_party_name(PartyName::new(name))
        .with_postal_address(address)
        .with_party_tax_scheme(
            PartyTaxScheme::new(vat_scheme()).with_company_id(format!("BE{enterprise_number}")),
        )
        .with_party_legal_entity(
            PartyLegalEntity::new()
                .with_registration_name(name)
                .with_company_id(enterprise_id()),
        )
}

fn main() -> Result<(), Box<dyn Error>> {
    let issue_date = NaiveDate::from_ymd_opt(2026, 3, 9).ok_or("invalid issue date")?;
    let due_date = NaiveDate::from_ymd_opt(2026, 4, 8).ok_or("invalid due date")?;

    let line = InvoiceLine::new(
        "1",
        eur("100.00")?,
        Item::new()
            .with_name("Consulting")
            .with_classified_tax_category(standard_rate()),
    )
    .with_invoiced_quantity(Quantity::with_unit(2, UnitCode::Hour))
    .with_price(Price::new(eur("50.00")?));

    let totals = MonetaryTotal::new(eur("121.00")?)
        .with_line_extension_amount(eur("100.00")?)
        .with_tax_exclusive_amount(eur("100.00")?)
        .with_tax_inclusive_amount(eur("121.00")?);
    let tax_total = TaxTotal::new(eur("21.00")?).with_tax_subtotal(
        TaxSubtotal::new(eur("21.00")?, standard_rate()).with_taxable_amount(eur("100.00")?),
    );
    let payment = PaymentMeans::new(PaymentMeansCode::CreditTransfer)
        .with_payment_id("INV-2026-001")
        .with_payee_financial_account(FinancialAccount::new().with_id("BE68539007547034"));

    // `new` takes what the UBL schema requires. Everything Peppol requires on
    // top of that is added with the `with_*` methods.
    let invoice = Invoice::new(
        "INV-2026-001",
        issue_date,
        SupplierParty::new().with_party(belgian_party("Supplier BV", "0123456749")),
        CustomerParty::new().with_party(belgian_party("Customer NV", "0987654394")),
        totals,
        vec![line],
    )
    .with_customization_id(PEPPOL_CUSTOMIZATION)
    .with_profile_id(PEPPOL_PROFILE)
    .with_due_date(due_date)
    .with_invoice_type_code(InvoiceTypeCode::CommercialInvoice)
    .with_document_currency_code(CurrencyCode::Eur)
    .with_buyer_reference("PO-4711")
    .with_payment_means(payment)
    .with_tax_total(tax_total);

    print!("{}", invoice.to_xml());
    Ok(())
}
