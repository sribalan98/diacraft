//! Kani proof that the EMF writer's budget ([`Out`]) holds its caps: from **any** counts within them, one charge of any size leaves every count of
//! points, work and records within its cap, and none wraps. One step from any state stands for every sequence of charges.
//!
//! The states and the charges (`any_out`, `any_charge`) come from `records/kani_k10.rs`, which proves when a charge is refused and what it adds.

use super::*;
use crate::records::kani_k10::{Counts, any_charge, any_out, charge, counts};

/// Every count within its cap.
fn caps_kept(c: &Counts) -> bool {
    c.points <= MAX_POINTS
        && c.plus_points <= MAX_POINTS
        && c.reader_points <= READER_POINTS
        && c.reader_work <= READER_WORK
        && c.plus_reader_points <= READER_POINTS
        && c.plus_reader_work <= READER_WORK
        && c.reader_records <= READER_RECORDS
}

/// From any state whose counts are within their caps, refused or not, one charge of any size keeps every count within its cap, and no count
/// wraps: each only grows. The bytes, the records, the Dual flag and the section are left alone.
#[kani::proof]
fn no_charge_passes_a_cap_or_wraps_a_count() {
    let mut out = any_out();
    let before = counts(&out);
    kani::assume(caps_kept(&before));
    let c = any_charge();
    let ok = charge(&mut out, c);
    let after = counts(&out);
    assert!(caps_kept(&after));
    assert!(
        after.points >= before.points
            && after.plus_points >= before.plus_points
            && after.reader_points >= before.reader_points
            && after.reader_work >= before.reader_work
            && after.plus_reader_points >= before.plus_reader_points
            && after.plus_reader_work >= before.plus_reader_work
            && after.reader_records >= before.reader_records
    );
    assert!(after.len == before.len && after.cap == before.cap && after.records == before.records);
    assert!(after.dual == before.dual && after.section == before.section);
    kani::cover!(ok & (after.points == MAX_POINTS), "a charge that ends exactly at the points cap");
    kani::cover!(ok & (after.plus_reader_work == READER_WORK), "a charge that ends exactly at the reader's work cap");
    kani::cover!(!ok & before.refused.is_none(), "a charge that passes a cap");
}
