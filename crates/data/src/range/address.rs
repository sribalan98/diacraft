//! One-based locations as recorded in the workbook.

/// One-based locations as recorded in the workbook.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Address {
    pub row: usize,
    pub col: usize,
}

impl Address {
    pub fn parse(s: &str) -> Option<Self> {
        let mut letters = s.strip_prefix('$').unwrap_or(s);
        let end = letters.bytes().position(|b| !b.is_ascii_alphabetic())?;
        let row = letters.get(end..)?;
        let row = row.strip_prefix('$').unwrap_or(row);
        if row.is_empty() || !row.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let row: usize = row.parse().ok()?;
        letters = letters.get(..end)?;
        let col = letters.bytes().try_fold(0usize, |n, b| n.checked_mul(26)?.checked_add(usize::from(b.to_ascii_uppercase() - b'A' + 1)))?;
        ((1..=1_048_576).contains(&row) && (1..=16_384).contains(&col)).then_some(Self { row, col })
    }
}

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/data/src/range/address/kani_proofs.rs"]
mod kani_proofs;
