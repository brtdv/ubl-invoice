//! Helpers shared by the integration tests.

// Every test binary compiles this module on its own and uses a different
// subset of it, so an item that one binary does not call is not dead code.
#![allow(
    dead_code,
    reason = "each test binary uses only part of the shared helpers"
)]

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use chrono::{NaiveDate, NaiveTime};
use rust_decimal::Decimal;
use ubl_invoice::cac::{
    Address, Branch, Contact, Country, CreditNoteLine, CustomerParty, DebitNoteLine, Delivery,
    FinancialAccount, InvoiceLine, Item, Location, MonetaryTotal, OrderLineReference,
    OrderReference, Party, PartyIdentification, PartyLegalEntity, PartyName, PartyTaxScheme,
    PaymentMeans, PaymentTerms, Period, Price, SupplierParty, TaxCategory, TaxScheme, TaxSubtotal,
    TaxTotal,
};
use ubl_invoice::documents::{CreditNote, DebitNote, Invoice};
use ubl_invoice::types::{Amount, Numeric, Quantity};

/// Reads a file from `tests/fixtures`.
pub fn fixture(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// The outcome of checking a document against its UBL 2.1 schema.
pub enum SchemaCheck {
    Valid,
    Invalid(String),
    /// The check could not run: `xmllint` or the schemas are not available.
    Unavailable(String),
}

/// Validates `xml` against the official XSD of the given document type.
///
/// The schemas live in `spec/` at the workspace root and are not part of the
/// published crate, and `xmllint` is an external tool. When either is absent
/// the check reports [`SchemaCheck::Unavailable`] instead of failing, so the
/// test suite still runs from a packaged crate.
pub fn check_schema(xml: &str, document_type: &str) -> SchemaCheck {
    let schema = workspace_root()
        .join("spec/xsd/os-UBL-2.1/maindoc")
        .join(format!("UBL-{document_type}-2.1.xsd"));
    if !schema.exists() {
        return SchemaCheck::Unavailable(format!("{} does not exist", schema.display()));
    }

    let child = Command::new("xmllint")
        .args(["--noout", "--schema"])
        .arg(&schema)
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn();
    let mut child = match child {
        Ok(child) => child,
        Err(error) => return SchemaCheck::Unavailable(format!("xmllint did not start: {error}")),
    };

    {
        use std::io::Write as _;
        let mut stdin = child.stdin.take().expect("stdin was requested as piped");
        stdin
            .write_all(xml.as_bytes())
            .expect("xmllint closed its input early");
    }
    let output = child.wait_with_output().expect("xmllint did not finish");

    if output.status.success() {
        SchemaCheck::Valid
    } else {
        SchemaCheck::Invalid(String::from_utf8_lossy(&output.stderr).into_owned())
    }
}

/// Asserts that `xml` is valid for its schema, or skips when that cannot be checked.
pub fn assert_schema_valid(xml: &str, document_type: &str) {
    match check_schema(xml, document_type) {
        SchemaCheck::Valid => {}
        SchemaCheck::Invalid(report) => panic!("not a valid UBL {document_type}:\n{report}\n{xml}"),
        SchemaCheck::Unavailable(reason) => eprintln!("schema check skipped: {reason}"),
    }
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// An EUR amount from a mantissa and a scale: `eur(1210, 2)` is `12.10`.
///
/// Amounts are written with exactly the decimals the `Decimal` holds, so the
/// scale is part of what a test asserts on.
pub fn eur(mantissa: i64, scale: u32) -> Amount {
    Amount::new(Decimal::new(mantissa, scale), "EUR")
}

/// A calendar date.
pub fn date(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).expect("test dates are valid calendar dates")
}

/// A time of day.
pub fn time(hour: u32, minute: u32, second: u32) -> NaiveTime {
    NaiveTime::from_hms_opt(hour, minute, second).expect("test times are valid times of day")
}

/// The issue date of every document the builders below create.
pub fn issue_date() -> NaiveDate {
    date(2026, 11, 1)
}

/// A whole number as the percent or numeric value of an element.
pub fn numeric(value: i64) -> Numeric {
    Numeric::new(Decimal::from(value))
}

/// A whole number of units, as an unqualified quantity.
pub fn quantity(value: i64) -> Quantity {
    Quantity::new(Decimal::from(value))
}

/// A postal address in Gent.
pub fn address() -> Address {
    Address::new()
        .with_street_name("Korenmarkt")
        .with_building_number("1")
        .with_city_name("Gent")
        .with_postal_zone("9000")
        .with_country(Country::new().with_identification_code("BE"))
}

/// A party with a name and a postal address.
pub fn named_party(name: &str) -> Party {
    Party::new()
        .with_party_name(PartyName::new(name))
        .with_postal_address(address())
}

/// A contact with every channel filled in.
pub fn contact() -> Contact {
    Contact::new()
        .with_name("Client name")
        .with_electronic_mail("email@client.com")
        .with_telephone("0032 472 123 456")
        .with_telefax("0032 9 1234 567")
}

/// The seller of the documents the builders below create.
pub fn supplier() -> SupplierParty {
    SupplierParty::new().with_party(named_party("Supplier Company Name"))
}

/// The buyer of the documents the builders below create.
pub fn customer() -> CustomerParty {
    CustomerParty::new().with_party(named_party("My client"))
}

/// The 21% VAT category used by every builder.
pub fn vat_category() -> TaxCategory {
    TaxCategory::new(TaxScheme::new().with_id("VAT"))
        .with_id("S")
        .with_percent(numeric(21))
}

/// A tax total of 2.10 on a taxable amount of 10.00.
pub fn tax_total() -> TaxTotal {
    TaxTotal::new(eur(210, 2)).with_tax_subtotal(
        TaxSubtotal::new(eur(210, 2), vat_category()).with_taxable_amount(eur(1000, 2)),
    )
}

/// A product that costs 10.00 per unit.
pub fn product() -> Item {
    Item::new()
        .with_name("Product Name")
        .with_description("Product Description")
}

/// A unit price of 10.00.
pub fn price() -> Price {
    Price::new(eur(1000, 2)).with_base_quantity(quantity(1))
}

/// An invoice line for one product at 10.00.
pub fn invoice_line(id: &str) -> InvoiceLine {
    invoice_line_for(id, product())
}

/// An invoice line of 10.00 for the given item.
pub fn invoice_line_for(id: &str, item: Item) -> InvoiceLine {
    InvoiceLine::new(id, eur(1000, 2), item)
        .with_invoiced_quantity(Quantity::with_unit(Decimal::from(1), "C62"))
        .with_price(price())
        .with_tax_total(TaxTotal::new(eur(210, 2)))
}

/// The monetary total that belongs to [`invoice_line`] and [`tax_total`].
pub fn monetary_total() -> MonetaryTotal {
    MonetaryTotal::new(eur(1210, 2))
        .with_line_extension_amount(eur(1000, 2))
        .with_tax_exclusive_amount(eur(1000, 2))
        .with_tax_inclusive_amount(eur(1210, 2))
}

/// The smallest realistic invoice: two parties, one line and the totals.
pub fn simple_invoice() -> Invoice {
    Invoice::new(
        "1234",
        issue_date(),
        supplier(),
        customer(),
        monetary_total(),
        vec![invoice_line("1")],
    )
    .with_tax_total(tax_total())
}

/// The invoice most PHP write tests build: a supplier with a physical
/// location, a customer with a contact, and three lines that differ in how
/// they carry an accounting cost.
pub fn rich_invoice() -> Invoice {
    let period = || Period::new().with_start_date(issue_date());
    let line = |accounting_cost: fn(InvoiceLine) -> InvoiceLine| {
        accounting_cost(
            invoice_line("1")
                .with_invoice_period(period())
                .with_order_line_reference(OrderLineReference::new("#ABC123")),
        )
    };
    let lines = vec![
        line(|line| line),
        line(|line| line.with_accounting_cost("Product 123")),
        line(|line| line.with_accounting_cost_code("Product 123")),
    ];
    let supplier = SupplierParty::new().with_party(
        named_party("Supplier Company Name")
            .with_physical_location(Location::new().with_address(address())),
    );
    let customer = CustomerParty::new()
        .with_supplier_assigned_account_id("10001")
        .with_party(named_party("My client").with_contact(contact()));
    Invoice::new(
        "1234",
        issue_date(),
        supplier,
        customer,
        monetary_total(),
        lines,
    )
    .with_copy_indicator(false)
    .with_issue_time(time(12, 30, 0))
    .with_tax_total(tax_total())
}

/// An invoice with the elements the EN 16931 rules ask for: a customization
/// id, legal entities and VAT numbers, payment means, payment terms, a
/// delivery, an order reference and a buyer reference.
pub fn en16931_invoice() -> Invoice {
    let vat = || TaxScheme::new().with_id("VAT");
    let postal_address = Address::new()
        .with_street_name("Korenmarkt 1")
        .with_additional_street_name("Building A")
        .with_city_name("Gent")
        .with_postal_zone("9000")
        .with_country(Country::new().with_identification_code("BE"));
    let company = |name: &str, registration: &str| {
        Party::new()
            .with_party_identification(PartyIdentification::new("BE123456789"))
            .with_party_name(PartyName::new(name))
            .with_postal_address(postal_address.clone())
            .with_party_tax_scheme(PartyTaxScheme::new(vat()).with_company_id("BE123456789"))
            .with_party_legal_entity(
                PartyLegalEntity::new()
                    .with_registration_name(name)
                    .with_company_id(registration),
            )
    };
    let payment_means = PaymentMeans::new("30")
        .with_payment_id("our invoice 1234")
        .with_payee_financial_account(
            FinancialAccount::new()
                .with_id("NL00RABO0000000000")
                .with_name("Customer Account Holder")
                .with_financial_institution_branch(Branch::new().with_id("RABONL2U")),
        );
    let item = product().with_classified_tax_category(vat_category());
    let line = invoice_line_for("1", item)
        .with_invoice_period(Period::new().with_start_date(issue_date()));
    let monetary_total = monetary_total().with_payable_rounding_amount(eur(0, 2));
    let delivery = Delivery::new()
        .with_actual_delivery_date(issue_date())
        .with_delivery_location(Location::new().with_address(
            Address::new().with_country(Country::new().with_identification_code("BE")),
        ));
    let supplier = SupplierParty::new().with_party(company("Supplier Company Name", "BE123456789"));
    let customer = CustomerParty::new().with_party(company(
        "Client Company Name",
        "Client Company Registration",
    ));
    let mut invoice = Invoice::new(
        "1234",
        issue_date(),
        supplier,
        customer,
        monetary_total,
        vec![line],
    )
    .with_customization_id("urn:cen.eu:en16931:2017")
    .with_note("invoice note")
    .with_delivery(delivery)
    .with_payment_terms(PaymentTerms::new().with_note("30 days net"))
    .with_invoice_period(Period::new().with_start_date(issue_date()))
    .with_payment_means(payment_means)
    .with_buyer_reference("BUYER_REF")
    .with_order_reference(OrderReference::new("5009567").with_sales_order_id("tRST-tKhM"))
    .with_tax_total(tax_total());
    // The line carries no tax total of its own in an EN 16931 invoice.
    invoice.invoice_line[0].tax_total.clear();
    invoice
}

/// The smallest realistic credit note.
pub fn simple_credit_note() -> CreditNote {
    let line = CreditNoteLine::new("1")
        .with_credited_quantity(Quantity::with_unit(Decimal::from(1), "C62"))
        .with_line_extension_amount(eur(1000, 2))
        .with_item(product())
        .with_price(price());
    CreditNote::new(
        "1234",
        issue_date(),
        supplier(),
        customer(),
        monetary_total(),
        vec![line],
    )
    .with_tax_total(tax_total())
}

/// The smallest realistic debit note.
pub fn simple_debit_note() -> DebitNote {
    let line = DebitNoteLine::new("1", eur(1000, 2))
        .with_debited_quantity(Quantity::with_unit(Decimal::from(1), "C62"))
        .with_item(product())
        .with_price(price());
    DebitNote::new(
        "1234",
        issue_date(),
        supplier(),
        customer(),
        monetary_total(),
        vec![line],
    )
    .with_tax_total(tax_total())
}

/// Encodes bytes as standard base64, the encoding of embedded binary objects.
///
/// The crate keeps the value of a `BinaryObject` as a base64 string and has
/// no encoder of its own, and the tests may not add a dependency for one.
pub fn base64_encode(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut encoded = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let group = chunk
            .iter()
            .enumerate()
            .fold(0_u32, |group, (index, byte)| {
                group | (u32::from(*byte) << (16 - 8 * index))
            });
        for position in 0..4 {
            if position <= chunk.len() {
                let index = (group >> (18 - 6 * position)) & 0x3F;
                encoded.push(char::from(ALPHABET[index as usize]));
            } else {
                encoded.push('=');
            }
        }
    }
    encoded
}

/// Reads a binary file from `tests/fixtures`.
pub fn fixture_bytes(name: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

const NAMESPACES: &str = concat!(
    " xmlns:cac=\"urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2\"",
    " xmlns:cbc=\"urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2\""
);

/// Wraps `children` in a root element of the given UBL document type.
pub fn ubl_xml(root: &str, children: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<{root} xmlns=\"urn:oasis:names:specification:ubl:schema:xsd:{root}-2\"{NAMESPACES}>\n{children}\n</{root}>"
    )
}

/// Two parties that only carry a name.
pub const NAMED_PARTIES: &str = r"
    <cac:AccountingSupplierParty><cac:Party><cac:PartyName><cbc:Name>Supplier</cbc:Name></cac:PartyName></cac:Party></cac:AccountingSupplierParty>
    <cac:AccountingCustomerParty><cac:Party><cac:PartyName><cbc:Name>Customer</cbc:Name></cac:PartyName></cac:Party></cac:AccountingCustomerParty>";

/// A zero tax total and a payable amount of 100.
pub const ZERO_TAX_AND_TOTAL: &str = r#"
    <cac:TaxTotal><cbc:TaxAmount currencyID="EUR">0</cbc:TaxAmount></cac:TaxTotal>
    <cac:LegalMonetaryTotal><cbc:PayableAmount currencyID="EUR">100</cbc:PayableAmount></cac:LegalMonetaryTotal>"#;

/// An invoice line of 100 with the item the schema requires.
pub const SIMPLE_INVOICE_LINE: &str = r#"
    <cac:InvoiceLine>
        <cbc:ID>1</cbc:ID>
        <cbc:InvoicedQuantity unitCode="C62">1</cbc:InvoicedQuantity>
        <cbc:LineExtensionAmount currencyID="EUR">100</cbc:LineExtensionAmount>
        <cac:Item><cbc:Name>Product</cbc:Name></cac:Item>
    </cac:InvoiceLine>"#;

/// A complete invoice with named parties, a single line and the totals.
///
/// `header` and `extra` are extra elements: `header` goes right after the
/// issue date, `extra` after the parties. Reading ignores element order, so
/// tests only need to place them somewhere inside the root.
pub fn invoice_xml(header: &str, extra: &str) -> String {
    ubl_xml(
        "Invoice",
        &format!(
            "<cbc:ID>123</cbc:ID><cbc:IssueDate>2024-01-01</cbc:IssueDate>{header}{NAMED_PARTIES}{extra}{ZERO_TAX_AND_TOTAL}{SIMPLE_INVOICE_LINE}"
        ),
    )
}
