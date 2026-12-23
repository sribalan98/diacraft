//! Whether the entry a save makes for a group says what the file's entry says: its numbers are worked out again from the members, a few roundings off.

use super::{ATTR_CONNECTS, ATTR_ENDS, ATTR_FRAME, ATTR_MEMBERS_BOX, ATTR_TURN, four_numbers, parse_turn};
use crate::ext::payload::Glue;
use crate::write::elements::own;

/// How far, in millionths of an inch, the place of a glued end in two [`ATTR_CONNECTS`] values may differ and be one place: a rounding of the same number to either side.
const SAME_END_PLACE: i64 = 2;

/// How far a carried turn read again may be from the one the session holds and be it still (radians): a save of what was read writes the same turn.
const SAME_TURN: f64 = 1e-12;

/// How far a number of a kept frame read again may be from the one the session holds and still be it, as a part of its size and an inch: a billionth. The box of a group's
/// members read again is worked from the members' places, which the file holds within [`crate::write::markup::lengths::TOLERANCE`] of the session's; a few such roundings add up past that
/// figure but stay far below a billionth.
const SAME_FRAME_NUMBER: f64 = 1e-9;

/// Whether two values of the attribute `key` of a group's entry say the same: the same text, or, for the two attributes of a kept frame, four numbers each that are the same within
/// [`SAME_FRAME_NUMBER`] (the box of the members of a group read again is a few roundings from the session's, and that is no change of the group), or, for a turn, the turn within
/// [`SAME_TURN`] radian, the same flips and the same angle of the group's own.
fn same_entry_value(key: &str, a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    if key == ATTR_CONNECTS {
        return same_glue(a, b);
    }
    if key == ATTR_TURN {
        let same_own = |p: Option<f64>, q: Option<f64>| match (p, q) {
            (Some(p), Some(q)) => (p - q).abs() <= SAME_TURN * (1.0 + p.abs()),
            (p, q) => p.is_none() && q.is_none(),
        };
        return matches!((parse_turn(a), parse_turn(b)), (Some((p, p_own)), Some((q, q_own)))
            if p.flips == q.flips && own::wrap_turn(p.angle - q.angle).abs() <= SAME_TURN && same_own(p_own, q_own));
    }
    if key != ATTR_MEMBERS_BOX && key != ATTR_FRAME && key != ATTR_ENDS {
        return false;
    }
    match (four_numbers(a), four_numbers(b)) {
        (Some(p), Some(q)) => p.iter().zip(q.iter()).all(|(x, y)| (x - y).abs() <= SAME_FRAME_NUMBER * (1.0 + x.abs().max(y.abs()))),
        _ => false,
    }
}

/// Whether two [`ATTR_CONNECTS`] values say the same glue, each end at the same place but for a rounding ([`SAME_END_PLACE`]).
fn same_glue(a: &str, b: &str) -> bool {
    let near = |p: i64, q: i64| p.abs_diff(q) <= SAME_END_PLACE.unsigned_abs();
    let same = |(p, q): (&str, &str)| match (Glue::parse(p), Glue::parse(q)) {
        (Some(p), Some(q)) => near(p.at.0, q.at.0) && near(p.at.1, q.at.1) && Glue { at: q.at, ..p } == q,
        _ => p == q,
    };
    a.split_ascii_whitespace().count() == b.split_ascii_whitespace().count() && a.split_ascii_whitespace().zip(b.split_ascii_whitespace()).all(same)
}

/// Whether two lists of attributes of a group's entry say the same: the same names in the same order, each value the same by [`same_entry_value`].
pub(crate) fn same_entry_attrs(a: &[(String, String)], b: &[(String, String)]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|((ka, va), (kb, vb))| ka == kb && same_entry_value(ka, va, vb))
}
