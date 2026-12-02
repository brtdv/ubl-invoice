//! Create, read and validate UBL 2.1 documents.
//!
//! [UBL](https://docs.oasis-open.org/ubl/UBL-2.1.html) is the XML format behind
//! electronic invoicing in Europe: an EN 16931 or Peppol BIS invoice is a UBL
//! `Invoice` document with extra rules on top. This crate models every UBL 2.1
//! document type as plain Rust structs, generated from the official XSD files.
//!
//! # Layout
//!
//! - [`documents`]: one struct per document type, such as
//!   [`Invoice`](documents::Invoice) and [`CreditNote`](documents::CreditNote).
//! - [`cac`]: the aggregates documents are built from, such as
//!   [`Party`](cac::Party) and [`TaxTotal`](cac::TaxTotal).
//! - [`types`]: the value types of leaf elements, such as
//!   [`Amount`](types::Amount) and [`Identifier`](types::Identifier).
//! - [`codes`]: the Peppol code lists as enums, such as
//!   [`TaxCategoryCode`](codes::TaxCategoryCode) and [`UnitCode`](codes::UnitCode).
//! - [`ext`]: UBL extensions.
//! - [`Document`]: the trait every document type implements, with
//!   [`to_xml`](Document::to_xml) and [`from_xml`](Document::from_xml).

pub mod cac;
pub mod codes;
mod document;
pub mod documents;
mod error;
pub mod ext;
pub mod types;
mod xml;

pub use document::{Document, WriteOptions};
pub use error::Error;
// Amounts and quantities are decimals, so callers need the type to build them.
pub use rust_decimal::Decimal;
pub use xml::{CAC_NAMESPACE, CBC_NAMESPACE, EXT_NAMESPACE};

// Compiles the examples in the README as doctests, so that what the crate
// page shows keeps working.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
