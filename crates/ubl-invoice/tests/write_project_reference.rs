//! Writes a project reference on an EN 16931 style invoice. Ported from `Write/ProjectReferenceTest.php`.
//!
//! Not ported: the PHP class holds an unused path to an EN 16931 XSLT file, and
//! the test only validates against the UBL schema, as this one does.

mod common;

use common::{assert_schema_valid, en16931_invoice};
use ubl_invoice::Document;
use ubl_invoice::cac::ProjectReference;
use ubl_invoice::documents::Invoice;

fn invoice_with_project_reference() -> Invoice {
    en16931_invoice().with_project_reference(ProjectReference::new("Project1234"))
}

#[test]
fn invoice_with_project_reference_is_schema_valid() {
    let xml = invoice_with_project_reference().to_xml();

    assert_schema_valid(&xml, "Invoice");
}

#[test]
fn invoice_writes_the_project_reference_id() {
    let xml = invoice_with_project_reference().to_xml();

    assert!(
        xml.contains("<cac:ProjectReference>\n    <cbc:ID>Project1234</cbc:ID>"),
        "{xml}"
    );
}
