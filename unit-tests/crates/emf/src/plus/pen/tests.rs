use super::*;
use crate::plus::{CAP_ROUND, DASH_CAP_ROUND, JOIN_MITER_CLIPPED, JOIN_ROUND};

#[test]
fn a_pen_has_the_reference_app_s_flags_and_sizes() {
    let pen = Pen { width: 4.0, start_cap: CAP_FLAT, end_cap: CAP_FLAT, join: JOIN_ROUND, miter: None, dashes: None, argb: 0xFF00_0000 };
    // Flat caps, a round join: no cap fields.
    assert_eq!((pen.flags(), pen.data().0.len()), (0x88, 40));
    // The reference app's two pens: flat with a mitre 44 bytes (a 56-byte record), round 48 (60).
    let mitred = Pen { miter: Some(3.0), join: JOIN_MITER_CLIPPED, ..pen.clone() };
    assert_eq!((mitred.flags(), mitred.data().0.len()), (0x98, 44));
    let round = Pen { start_cap: CAP_ROUND, end_cap: CAP_ROUND, ..pen.clone() };
    assert_eq!((round.flags(), round.data().0.len()), (0x8E, 48));
    // Dashed: 60 bytes with two lengths, flat caps and a mitre; round 68; 4 more a length.
    let dashed = Pen { dashes: Some((DASH_CAP_FLAT, vec![7.0, 5.0])), ..mitred.clone() };
    assert_eq!((dashed.flags(), dashed.data().0.len()), (0x1B8, 60));
    let round_dashed = Pen { dashes: Some((DASH_CAP_ROUND, vec![7.0, 5.0])), ..round };
    assert_eq!((round_dashed.flags(), round_dashed.data().0.len()), (0x1EE, 68));
    assert_eq!(Pen { dashes: Some((DASH_CAP_FLAT, vec![1.0; 4])), ..mitred }.data().0.len(), 68);
    // Two caps that differ are both written.
    assert_eq!(Pen { end_cap: CAP_ROUND, ..pen }.flags(), 0x8E);
}
