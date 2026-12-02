//! Builds a credit note that refunds one line of an earlier invoice.
//!
//! ```sh
//! cargo run --example credit_note
//! ```
//!
//! A credit note has the same parts as an invoice. It differs in the names of
//! a few elements (`CreditNoteLine`, `CreditedQuantity`) and it points at the
//! invoice it corrects through a billing reference.

use std::error::Error;

use chrono::NaiveDate;
use ubl_invoice::cac::{
    BillingReference, CreditNoteLine, CustomerParty, DocumentReference, Item, MonetaryTotal, Party,
    PartyName, SupplierParty,
};
use ubl_invoice::codes::{CreditNoteTypeCode, CurrencyCode, UnitCode};
use ubl_invoice::documents::CreditNote;
use ubl_invoice::types::{Amount, Quantity};
use ubl_invoice::{Decimal, Document};

fn eur(amount: &str) -> Result<Amount, rust_decimal::Error> {
    Ok(Amount::new(amount.parse::<Decimal>()?, CurrencyCode::Eur))
}

fn named_party(name: &str) -> Party {
    Party::new().with_party_name(PartyName::new(name))
}

fn main() -> Result<(), Box<dyn Error>> {
    let issue_date = NaiveDate::from_ymd_opt(2026, 3, 16).ok_or("invalid issue date")?;

    let line = CreditNoteLine::new("1")
        .with_credited_quantity(Quantity::with_unit(1, UnitCode::Hour))
        .with_line_extension_amount(eur("50.00")?)
        .with_item(Item::new().with_name("Consulting"));

    let corrected_invoice = BillingReference::new()
        .with_invoice_document_reference(DocumentReference::new("INV-2026-001"));

    let credit_note = CreditNote::new(
        "CN-2026-001",
        issue_date,
        SupplierParty::new().with_party(named_party("Supplier BV")),
        CustomerParty::new().with_party(named_party("Customer NV")),
        MonetaryTotal::new(eur("50.00")?),
        vec![line],
    )
    .with_credit_note_type_code(CreditNoteTypeCode::CreditNote)
    .with_document_currency_code(CurrencyCode::Eur)
    .with_note("One hour was invoiced twice.")
    .with_billing_reference(corrected_invoice);

    print!("{}", credit_note.to_xml());
    Ok(())
}
