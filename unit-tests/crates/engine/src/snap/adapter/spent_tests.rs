use super::*;

#[test]
#[expect(clippy::cast_possible_truncation, reason = "MAX_VISITS and the other Spent MAX_ caps are small, below u32")]
fn the_first_budget_of_a_call_is_the_engines_caps_and_each_later_one_is_what_the_call_has_left() {
    let mut spent = Spent::new();
    let b = spent.budget();
    assert_eq!(
        (b.window_visits, b.candidates, b.own, b.points, b.outlines, b.pieces, b.pairs, b.row),
        (
            MAX_VISITS as u32,
            MAX_CANDIDATES as u32,
            MAX_OWN_POINTS as u32,
            MAX_TARGET_POINTS as u32,
            MAX_CANDIDATES as u32,
            MAX_TARGET_PIECES as u32,
            MAX_PATH_PAIRS as u32,
            MAX_CANDIDATES as u32
        )
    );
    // The caps the library sets for itself are not the engine's to change.
    let own = cs::Budget::default();
    assert_eq!((b.line_steps, b.solves, b.marks, b.detail), (own.line_steps, own.solves, own.marks, own.detail));
    // A query that spent most of the call's points, pieces and pairs leaves the rest to the next.
    spent.add(&cs::Work { points: 4_000, pieces: 16_000, pairs: 60, ..cs::Work::default() });
    let b = spent.budget();
    assert_eq!((b.points, b.pieces, b.pairs), (96, 384, 4));
    // Spending more than a cap leaves none, and does not wrap.
    spent.add(&cs::Work { points: u64::MAX, pieces: 1 << 40, pairs: 100, ..cs::Work::default() });
    let b = spent.budget();
    assert_eq!((b.points, b.pieces, b.pairs), (0, 0, 0));
}
