//! Kani harnesses of `draw::change`: the row of a connection point that a glued end names.

/// `draw::change::glue_index` (an end glued to a connection point of the shape that changed) for **every** `ToPart` or none: the row of the point exactly
/// from part 100, and then 100 less than the part.
#[kani::proof]
fn a_glued_end_names_a_connection_point_row_exactly_from_part_one_hundred() {
    let c = diacraft_doc::Connect { to_part: kani::any(), ..Default::default() };
    let got = super::change::glue_index(&c);
    match c.to_part {
        Some(part) if part >= 100 => {
            assert!(got == Some(part - 100));
        }
        _ => {
            assert!(got.is_none());
        }
    }
    kani::cover!(got == Some(0), "the first row");
    kani::cover!(c.to_part.is_some() & got.is_none(), "a part of the shape that is no connection point");
    std::mem::forget(c);
}
