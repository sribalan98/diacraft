//! The fuzz target's law (`crates/emf/fuzz/src/lib.rs`) on crafted recipes and on generated ones, in every test run.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "the fuzz recipe's small values fit the byte and index fields"
)]

#[path = "../../../../crates/emf/fuzz/src/lib.rs"]
pub(crate) mod law;

/// A recipe for each kind of call, each area and each cap, with numbers at the edges.
#[test]
fn crafted_recipes_hold_the_law() {
    let mut crafted: Vec<Vec<u8>> = Vec::new();
    // The second byte 1 writes an EMF+ Dual file, 5 the GDI records alone.
    for mode in [1u8, 5] {
        for head in [0u8, 9, 17, 46, 64, 130, 200, 255] {
            for kind in 0u8..12 {
                let mut r = vec![head, mode];
                for k in 0u8..40 {
                    r.push(kind);
                    r.push(k.wrapping_mul(53));
                    r.push(k.wrapping_mul(7).wrapping_add(3));
                }
                crafted.push(r);
            }
        }
        // Clips nested past the cap, then a fill under them.
        let mut deep = vec![9u8, mode];
        for _ in 0..70 {
            deep.extend_from_slice(&[5, 3, 1, 4, 4, 4, 1]);
        }
        deep.extend_from_slice(&[0, 3, 1, 4, 4, 4, 2, 0]);
        crafted.push(deep);
    }
    for r in &crafted {
        law::check(r);
    }
}

/// Recipes from a fixed generator, fixed in number.
#[test]
fn generated_recipes_hold_the_law() {
    let mut state = 0x9E37_79B9_7F4A_7C15u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for _ in 0..3_000 {
        let len = (next() % 400) as usize;
        let data: Vec<u8> = (0..len).map(|_| next() as u8).collect();
        law::check(&data);
    }
}

/// Found by the fuzzer (`emf_write`, a timeout): a see-through line 90,000,000 inches wide with round joins, whose outline at a quarter of a
/// twip was made of millions of pieces. A line whose width takes it past the coordinates a file holds is left out, and a line far larger than
/// any picture is outlined to a coarser tolerance, so each is quick.
#[test]
fn a_line_wider_than_the_file_s_coordinates_is_left_out_at_once() {
    use diacraft_color::Rgba;
    use diacraft_render::{Gradient, GradientKind, GradientStop, Paint, Target};
    use kurbo::{BezPath, Cap, Join, Point, Stroke};

    let mut p = BezPath::new();
    p.move_to((0.333, 0.333));
    p.curve_to((0.675, 0.675), (0.333, 0.333), (0.333, 0.333));
    p.curve_to((0.675, 0.675), (0.0, 0.0), (0.0, 0.9));
    p.close_path();
    let see = Paint::Solid(Rgba { r: 1, g: 2, b: 3, a: 77 });
    let radial = Paint::Gradient(Gradient {
        kind: GradientKind::Radial { center: Point::new(0.675, 0.675), radius: 0.675 },
        stops: vec![GradientStop { offset: 0.675, color: Rgba { r: 9, g: 9, b: 9, a: 254 } }],
    });
    for (width, paint) in [(9.0e7, &see), (9.0e5, &radial), (20.0, &see)] {
        let mut t = crate::support::target(2.5, 1.0);
        let stroke = Stroke::new(width).with_caps(Cap::Round).with_join(Join::Round).with_dashes(0.0, [0.016_65; 15]);
        t.stroke(&p, &stroke, paint);
        t.stroke(&p, &Stroke::new(width).with_caps(Cap::Square).with_join(Join::Round), paint);
        let _ = t.finish(); // Left out, or drawn: the point is that it finishes.
    }
}

/// Found by the fuzzer (`emf_write`): a recipe whose fill is a triangle whose cubic runs past its end and back. The union of that fill under
/// the non-zero rule cuts the stretch out and back into a contour of its own, which the path library's sweep takes without a panic (`plus.rs`
/// holds the union). The law holds.
#[test]
fn a_recipe_whose_fill_runs_past_its_end_and_back_holds_the_law() {
    const RECIPE: &[u8] = &[1, 0x5b, 0x10, 0x35, 0x33, 1, 0, 0x33, 0x33, 0x5d, 0x5d, 0x5d];
    law::check(RECIPE);
}

/// A recipe of the GDI records alone whose see-through fills are cut over a gradient, found by the fuzzer. An imprecise root in the path library's
/// sweep would put a long edge 1.2e-6 off itself and reach a debug assertion of its own (`linesweeper`'s check of a curve order). The library would
/// catch the panic and refuse the boolean, so the fill would be its stopgap; only the fuzzer, which aborts on any panic, would stop there. The sweep
/// polishes that root (`scene.rs` holds that cut in `a_fill_with_a_long_edge_across_a_round_cap_is_cut`), and the writer makes no such cut of this
/// recipe. The law holds.
#[test]
fn a_recipe_whose_cut_met_the_sweep_s_assertion_holds_the_law() {
    const RECIPE: &[u8] = &[
        10, 44, 44, 44, 44, 255, 255, 255, 255, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 36, 0, 5, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 255, 255, 255, 255, 255, 255, 255, 44, 44, 255, 255, 255, 255, 191, 255, 44, 44, 44, 44, 44, 44, 44, 44, 130, 0, 0,
        0, 130, 0, 0, 0, 130, 0, 0, 0, 24, 0, 0, 0, 130, 0, 0, 0, 130, 0, 0, 0, 130, 0, 0, 0, 130, 0, 0, 0, 130, 0, 0, 0, 130, 0, 0, 0, 130, 0, 0, 0,
        130, 0, 0, 0, 130, 0, 0, 0, 130, 0, 0, 0, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 255, 44, 44, 255, 255, 255,
        255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 44, 44, 255, 255, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 255, 116, 116, 99,
        102, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 44, 44, 255, 255, 255, 255, 255, 255, 44, 44, 44, 44, 44, 54, 54, 54, 54,
        54, 53, 255, 255, 255, 255, 44, 44, 44, 44, 44, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 44, 44, 44, 44, 44, 44, 44, 44, 44, 44, 44, 44,
        44, 44, 44, 44, 44, 44, 44, 44, 44, 44, 44, 44, 44, 44, 255, 255, 255, 255, 255, 255, 255, 255, 255, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46,
        46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46,
        46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46,
        46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 54, 54,
        255, 255, 255, 255, 44, 44, 44, 44, 44, 54, 54, 54, 54, 54, 54, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 46, 255, 255, 255, 255,
        255, 255, 255, 255, 255, 255, 255, 255, 1, 255, 0, 0, 3, 44, 44, 44, 44, 44, 44, 44, 227, 44, 44, 44, 44, 44, 44,
    ];
    law::check(RECIPE);
}
