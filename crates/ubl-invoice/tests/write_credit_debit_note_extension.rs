//! Writes UBL extensions on credit notes and debit notes. Ported from
//! `Write/CreditDebitNoteExtensionTest.php`.

mod common;

use common::{fixture, simple_debit_note};
use ubl_invoice::documents::{CreditNote, DebitNote};
use ubl_invoice::ext::UblExtension;
use ubl_invoice::{Document, WriteOptions};

const CUSTOM_NAMESPACE: &str = "urn:example:custom-extension";

fn extension() -> UblExtension {
    UblExtension::new("<custom:Data>value</custom:Data>")
}

fn options() -> WriteOptions {
    WriteOptions::default().namespace("custom", CUSTOM_NAMESPACE)
}

fn credit_note_xml() -> String {
    CreditNote::from_xml(&fixture("UBL-CreditNote.xml"))
        .expect("the sample credit note is readable")
        .with_ubl_extension(extension())
        .to_xml_with(&options())
}

fn debit_note_xml() -> String {
    let debit_note: DebitNote = simple_debit_note().with_ubl_extension(extension());
    debit_note.to_xml_with(&options())
}

#[test]
fn credit_note_writes_the_extensions_wrapper_with_the_ext_prefix() {
    let xml = credit_note_xml();

    assert!(xml.contains("<ext:UBLExtensions>"), "{xml}");
}

#[test]
fn credit_note_writes_extension_content_with_the_declared_prefix() {
    let xml = credit_note_xml();

    assert!(xml.contains("<custom:Data>value</custom:Data>"), "{xml}");
}

#[test]
fn credit_note_declares_the_extra_namespace_on_the_root() {
    let xml = credit_note_xml();

    assert!(
        xml.contains(&format!("xmlns:custom=\"{CUSTOM_NAMESPACE}\"")),
        "{xml}"
    );
}

#[test]
fn credit_note_does_not_generate_numbered_prefixes() {
    let xml = credit_note_xml();

    assert!(!xml.contains("x1:"), "{xml}");
}

#[test]
fn debit_note_writes_the_extensions_wrapper_with_the_ext_prefix() {
    let xml = debit_note_xml();

    assert!(xml.contains("<ext:UBLExtensions>"), "{xml}");
}

#[test]
fn debit_note_writes_extension_content_with_the_declared_prefix() {
    let xml = debit_note_xml();

    assert!(xml.contains("<custom:Data>value</custom:Data>"), "{xml}");
}

#[test]
fn debit_note_declares_the_extra_namespace_on_the_root() {
    let xml = debit_note_xml();

    assert!(
        xml.contains(&format!("xmlns:custom=\"{CUSTOM_NAMESPACE}\"")),
        "{xml}"
    );
}

#[test]
fn debit_note_does_not_generate_numbered_prefixes() {
    let xml = debit_note_xml();

    assert!(!xml.contains("x1:"), "{xml}");
}
