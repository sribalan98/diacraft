//! The door sweep of the draw.io reader: deterministic hostile files in every `cargo test` run, each on a thread of its own with a wall-clock budget.
//! Three seeds are built in code by the testkit's encoder (a plain page, a compressed page and a file of two pages: vertices, an edge with a point, a
//! container and a label of HTML). Every class of the testkit's catalogue that needs no package is applied (`vsdx`'s `door.rs` has the list), with
//! loops of `parent`, `source` and `target` and a chain of cells each in the one before among the XML mutations. The engine opens draw.io files, so
//! the door is the engine's: a mutant is opened by `file.open`, which reads it, works every page out and routes the connectors, and one that gets in
//! has its first page drawn, a shape moved, the saves made and the opens of what they wrote (`diacraft_testkit::door::engine_door`).
//!
//! Before the engine meets a mutant the reader reads it on its own and is held to its own meter, whether it reads or refuses: the work it counted
//! (`ReadWork::total`, the sum of the units each loop charges before it runs) is within `Limits::max_read_work`. `DIACRAFT_DOOR_CASES=5000` looks
//! further; `DIACRAFT_DOOR_CASE=17 DIACRAFT_DOOR_DUMP=1` replays one case and keeps its file (`docs/testing.md`, "Hostile-file sweeps").

use std::sync::Arc;

use diacraft_mxfile::{Limits, ReadWork, read_counted};
use diacraft_testkit::door::{Config, Door, assert_every_class_is_made, engine_door, seeds, sweep};

macro_rules! door_parts {
    ($($part:ident => $k:literal),* $(,)?) => {
        $(
            mod $part {
                #[test]
                fn mutants_of_the_drawio_seeds_end_as_a_read_or_a_refusal_in_words_and_the_ones_that_get_in_go_through_the_rest_of_the_program() {
                    super::sweep_part($k);
                }
            }
        )*

        /// The parts there is a test for.
        const TESTED_PARTS: &[usize] = &[$($k),*];
    };
}

door_parts! {
    part_1 => 0,
    part_2 => 1,
    part_3 => 2,
    part_4 => 3,
    part_5 => 4,
    part_6 => 5,
}

/// The cases a run makes for the format when the environment says nothing.
const CASES: usize = 300;

/// The parts the sweep is cut into, each a test of its own that nextest runs side by side: a part makes the cases whose number leaves its number when divided by this count, so that the parts
/// together make the 300 cases, each once and with the number it has in the whole sweep. The seed of a case is its number modulo the three seeds, so each seed is in two parts.
const PARTS: usize = 6;

/// The reader's own meter on a read of `bytes`: the work it counted is within the limit, whether it read or refused.
fn held_to_its_work(bytes: &[u8]) {
    let limits = Limits::default();
    let mut work = ReadWork::default();
    // The read's result is the engine's to judge below; the meter is what is held here.
    let _ = read_counted(bytes, &limits, &mut work);
    assert!(work.total() <= limits.max_read_work, "{} steps of work against a limit of {}", work.total(), limits.max_read_work);
}

fn door() -> Door {
    let pipeline = |bytes: &[u8], extension: &str, case: usize| {
        held_to_its_work(bytes);
        engine_door(bytes, extension, case)
    };
    Door { name: "mxfile", seeds: seeds::drawio(), pipeline: Arc::new(pipeline) }
}

fn sweep_part(part: usize) {
    let door = door();
    let report = sweep(&door, &Config::from_env(CASES).of_part(part, PARTS));
    report.assert_clean();
    // A part holds a sixth of the cases, so it is asked for fewer classes than the whole sweep's six.
    report.assert_door(25, 3);
}

#[test]
fn the_parts_are_every_part_of_the_sweep_and_the_whole_make_a_mutant_of_every_class() {
    assert_eq!(TESTED_PARTS, (0..PARTS).collect::<Vec<_>>(), "a test for each part of the sweep");
    let door = door();
    assert_every_class_is_made(&door, &Config::from_env(CASES));
}
