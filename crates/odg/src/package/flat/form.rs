//! What a drawing is written as: a ZIP package (`.odg`, `.otg`) or one XML document (`.fodg`).

use crate::package::flat::HEAD_BYTES;

/// What a drawing is written as: a ZIP package (`.odg`, `.otg`) or one XML document (`.fodg`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Form {
    /// A ZIP package whose first entry is `mimetype` ([`crate::package`]).
    #[default]
    Package,
    /// One XML document whose root is `office:document`.
    Flat,
}

impl Form {
    /// The form `bytes` are read as: a flat document when they begin as XML does (after an optional byte-order mark and white space, a `<`) or
    /// in UTF-16 (read when a caller reads it directly, though [`crate::sniff`] does not tell it), and a package otherwise, so that bytes
    /// that are neither are refused as the archive reader refuses them (`not_zip`). Looks at the first [`HEAD_BYTES`] and no more.
    pub fn of(bytes: &[u8]) -> Form {
        if bytes.starts_with(b"PK") {
            return Form::Package;
        }
        if diacraft_container::xml_scan::is_utf16(bytes) {
            return Form::Flat;
        }
        let bom = if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) { 3 } else { 0 };
        // The first byte that is no white space, within the head: a `<` is XML, anything else (or nothing within the head) is not.
        let window = bytes.get(bom..HEAD_BYTES.min(bytes.len())).unwrap_or_default();
        match window.iter().find(|b| !matches!(b, b' ' | b'\t' | b'\r' | b'\n')) {
            Some(b'<') => Form::Flat,
            _ => Form::Package,
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/package/flat/form/tests.rs"]
mod tests;
