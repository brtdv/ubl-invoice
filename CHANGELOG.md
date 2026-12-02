# Changelog

Notable changes to `ubl-invoice`, newest first. The versions follow
[Semantic Versioning](https://semver.org/); while the crate is at 0.x, a new
minor version may change the API.

## 0.1.1 (2026-12-02)

### Added

- `BinaryObject::from_bytes` and `BinaryObject::to_bytes`, to embed a file
  and to get an attachment back out without handling Base64 yourself.
- `Error::InvalidBase64`, returned by `to_bytes` for content that is not
  valid Base64.
- Four runnable examples: `peppol_invoice`, `credit_note`,
  `invoice_with_attachment` and `read_invoice`.

## 0.1.0 (2026-12-02)

First release: the data model of all 65 UBL 2.1 document types with XML
reading and writing, and typed code lists.
