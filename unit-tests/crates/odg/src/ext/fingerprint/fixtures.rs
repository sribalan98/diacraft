use super::digest::{Digest, OFFSET};

/// The FNV-1a-64 of plain bytes: the published algorithm, with no field structure (what the vectors of the unit tests pin).
pub(super) fn fnv1a(bytes: &[u8]) -> u64 {
    let mut d = Digest(OFFSET);
    for b in bytes {
        d.byte(*b);
    }
    d.0
}
