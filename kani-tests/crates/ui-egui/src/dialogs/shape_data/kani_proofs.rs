//! The calendar a field's Calendar list is asked for (`calendar_key`) and the columns of the list in developer mode (`columns`).
//! Harness: `a_fields_calendar_key_is_its_named_calendar_or_none`.
//!
//! **Found by Kani:** the last column of a row can end past the row's right edge by rounding, also for a row whose edges are whole or half points (the
//! three parts, 0.42, 0.34 and 0.24, are each rounded, and so is each sum): a row from x = -61,440 to 3,840 gives a last right edge of 3,840.002. So the bound
//! without rounding does not hold, and no harness states it. Out of reach: the bound up to rounding (three
//! cells side by side, contiguous, ending at the row's right edge and bottom within 8 times `f32::EPSILON` of the sum of the sizes of the edge's coordinates), which ran
//! out of time (600 s) over any finite edges within 10^30 points and again over whole or half points within 1,048,576 points.
use super::*;
use diacraft_engine::draw::shapedata::CALENDARS;

/// `calendar_key` for **any** calendar a field may hold, or none: the calendar itself when the engine names it (a number under the table's 14), else 0 (Western); either
/// way a calendar the engine names.
#[kani::proof]
fn a_fields_calendar_key_is_its_named_calendar_or_none() {
    let held: Option<u32> = kani::any();
    let key = calendar_key(held);
    assert!(calendar_name(key).is_some());
    match held {
        Some(n) if usize::try_from(n).is_ok_and(|n| n < CALENDARS.len()) => {
            assert!(key == n);
        }
        _ => {
            assert!(key == 0);
        }
    }
    kani::cover!(held == Some(13), "the last calendar of the table");
    kani::cover!(held == Some(14), "the first number past the table");
    kani::cover!(held.is_none(), "no calendar");
}
