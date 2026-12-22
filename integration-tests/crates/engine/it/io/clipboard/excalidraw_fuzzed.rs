//! The fuzz target `scene_write` of `crates/engine/fuzz` run here: its law (`fuzz/src/scene.rs`, which `external_fuzzed` includes) held to drawings made from random bytes.

use std::panic::{AssertUnwindSafe, catch_unwind};

use diacraft_render::Renderer;

use crate::io::clipboard::external_fuzzed::law::scene::scene_write;

#[test]
#[expect(clippy::cast_possible_truncation, reason = "a byte is the low bits of the generator's state")]
fn the_law_holds_for_drawings_made_from_bytes() {
    let mut renderer = Renderer::with_shared_fonts(diacraft_engine::measure::use_bundled_fonts());
    scene_write(&mut renderer, b"");
    let mut broken = Vec::new();
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    for round in 0..400_usize {
        let mut input = Vec::new();
        for _ in 0..16 + round {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            input.push((state >> 32) as u8);
        }
        // Every input is tried, so that one run names each that breaks the law: the test's output holds its words.
        if catch_unwind(AssertUnwindSafe(|| scene_write(&mut renderer, &input))).is_err() {
            broken.push(round);
        }
    }
    assert!(broken.is_empty(), "the law does not hold for {} drawings: {broken:?}", broken.len());
}
