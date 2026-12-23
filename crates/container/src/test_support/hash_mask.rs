//! The alignment hash's mask as shipped: every bit is kept.

/// The mask the alignment hash is cut to: all 64 bits.
pub(crate) fn mask() -> u64 {
    u64::MAX
}
