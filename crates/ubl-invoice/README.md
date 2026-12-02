# ubl-invoice

[![crates.io](https://img.shields.io/crates/v/ubl-invoice.svg)](https://crates.io/crates/ubl-invoice)
[![docs.rs](https://img.shields.io/docsrs/ubl-invoice)](https://docs.rs/ubl-invoice)
[![CI](https://github.com/brtdv/ubl-invoice/actions/workflows/ci.yml/badge.svg)](https://github.com/brtdv/ubl-invoice/actions/workflows/ci.yml)

Create and read UBL 2.1 documents in Rust: EN 16931 and Peppol BIS Billing
invoices and credit notes, and the other 63 UBL document types.

```rust
use ubl_invoice::cac::{CustomerParty, InvoiceLine, Item, MonetaryTotal, SupplierParty};
use ubl_invoice::documents::Invoice;
use ubl_invoice::types::Amount;
use ubl_invoice::{Decimal, Document};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let amount = Amount::new("100.00".parse::<Decimal>()?, "EUR");
    let line = InvoiceLine::new("1", amount.clone(), Item::new().with_name("Consulting"));

    let invoice = Invoice::new(
        "INV-2026-001",
        chrono::NaiveDate::from_ymd_opt(2026, 3, 9).ok_or("invalid date")?,
        SupplierParty::new(),
        CustomerParty::new(),
        MonetaryTotal::new(amount),
        vec![line],
    )
    .with_buyer_reference("PO-4711");

    let xml = invoice.to_xml();
    let read_back = Invoice::from_xml(&xml)?;

    assert_eq!(read_back, invoice);
    Ok(())
}
```

The repository holds runnable examples for the common cases:

| Example | What it shows |
|---|---|
| [`peppol_invoice`](https://github.com/brtdv/ubl-invoice/blob/main/crates/ubl-invoice/examples/peppol_invoice.rs) | A complete Peppol BIS Billing invoice with parties, VAT and payment details |
| [`credit_note`](https://github.com/brtdv/ubl-invoice/blob/main/crates/ubl-invoice/examples/credit_note.rs) | A credit note that refers to the invoice it corrects |
| [`invoice_with_attachment`](https://github.com/brtdv/ubl-invoice/blob/main/crates/ubl-invoice/examples/invoice_with_attachment.rs) | Embedding a PDF and linking to an external document |
| [`read_invoice`](https://github.com/brtdv/ubl-invoice/blob/main/crates/ubl-invoice/examples/read_invoice.rs) | Reading an invoice and its attachments from a file |

```sh
cargo run --example peppol_invoice
```

## What you get

- **The whole of UBL 2.1.** One struct per type, generated from the official
  XSD files: 65 document types and 228 aggregates, each documented with the
  definition from the schema.
- **Mandatory elements at compile time.** `new` takes the elements the schema
  requires; a document that misses one does not compile. Every optional
  element has a chainable `with_*` method.
- **Exact amounts.** Amounts are decimals, never floats, and are written with
  the decimals you give them: `12.10` stays `12.10`.
- **Typed code lists.** Currencies, countries, units, VAT categories, payment
  means and Peppol address schemes as enums, generated from the Peppol code
  lists: `CurrencyCode::Eur`, `UnitCode::Hour`, `TaxCategoryCode::StandardRate`.
- **Lossless reading.** A document that is read and written again keeps its
  values, attributes and extensions.
- **Four dependencies:** `quick-xml`, `rust_decimal`, `chrono` and `thiserror`.

## Reading

```rust,no_run
use ubl_invoice::Document;
use ubl_invoice::documents::Invoice;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let xml = std::fs::read_to_string("invoice.xml")?;
    let invoice = Invoice::from_xml(&xml)?;

    println!("{} of {}", invoice.id.value, invoice.issue_date);
    for line in &invoice.invoice_line {
        println!("{}: {}", line.id.value, line.line_extension_amount.value);
    }
    Ok(())
}
```

Elements are matched by name, so their order in the input does not matter. A
document that lacks an element the schema requires gives an error that names
the element.

## Validating against EN 16931 and Peppol

The business rules live in a separate crate in the same repository,
[`ubl-validator`](https://github.com/brtdv/ubl-invoice/tree/main/crates/ubl-validator),
which runs the official Schematron rules without Java. It is kept apart
because its XPath engine brings a large dependency tree that belongs in your
tests, not in your application.

## UBL version

The model follows UBL 2.1, the version EN 16931 and Peppol BIS Billing are
bound to. It also reads UBL 2.0 documents and the UBL 2.1 subset of newer
versions.

## Licence

[MIT](https://github.com/brtdv/ubl-invoice/blob/main/LICENSE). This crate is a
Rust port of the PHP library
[`num-num/ubl-invoice`](https://github.com/num-num/ubl-invoice).
