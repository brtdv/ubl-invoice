//! Reads several notes of an invoice. Ported from `Read/MultipleNotesTest.php`.

mod common;

use common::invoice_xml;
use ubl_invoice::Document;
use ubl_invoice::documents::Invoice;
use ubl_invoice::types::Text;

const PMD: &str = "#PMD#Pénalités de retard : taux égal à trois fois le taux d'intérêt légal.";
const PMT: &str = "#PMT#En cas de retard de paiement, une indemnité forfaitaire de 40,00 € pour frais de recouvrement sera due (articles L.441-10 et D.441-5 du Code de commerce).";
const AAB: &str = "#AAB#Pas d'escompte pour paiement anticipé.";

fn invoice_with_three_notes() -> Invoice {
    let notes =
        format!("<cbc:Note>{PMD}</cbc:Note><cbc:Note>{PMT}</cbc:Note><cbc:Note>{AAB}</cbc:Note>");
    Invoice::from_xml(&invoice_xml(&notes, "")).expect("the invoice is readable")
}

#[test]
fn invoice_reads_every_note() {
    let invoice = invoice_with_three_notes();

    assert_eq!(invoice.note.len(), 3);
}

#[test]
fn invoice_reads_the_first_note_first() {
    let invoice = invoice_with_three_notes();

    assert_eq!(invoice.note[0], Text::new(PMD));
}

#[test]
fn invoice_reads_notes_in_document_order() {
    let invoice = invoice_with_three_notes();

    assert_eq!(
        invoice.note,
        [Text::new(PMD), Text::new(PMT), Text::new(AAB)]
    );
}
