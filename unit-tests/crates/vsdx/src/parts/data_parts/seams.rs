//! Seams for the fuzzers: the reader's pieces that a fuzz target calls directly.

use super::{Rowset, read_rowset};

/// The rowset of the bytes of a part, for the fuzzer: what [`read_rowset`] makes of them within the default XML limits.
pub fn rowset_of_bytes(bytes: &[u8]) -> Option<Rowset> {
    let root = diacraft_opc::xml::parse_with(bytes, &diacraft_opc::xml::XmlLimits::default()).ok()?;
    read_rowset(&root)
}
