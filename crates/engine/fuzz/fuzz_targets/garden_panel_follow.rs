//! `cargo fuzz run garden_panel_follow`: the rules of the raised bed garden and of the electrical panel, which run on an edit and not on a read. A drawing is opened from the
//! input's bytes, then one move, one `shapedata.set`, one duplicate, one delete and `panel.inspect` follow, each on a shape the input names or the first that fits (`fuzz/src/follow.rs` says
//! how an input is read, what is asserted and what the seeds are).
//!
//! The properties: nothing panics; no command reports a panic it caught; a drawing that holds the model's caps still does after every edit; the answers of the rules are within their limits.
//! No file is read or written: the drawing is held in memory.
//!
//! The recipe of a run by hand is in `docs/testing.md` ("How a target is run by hand"); no corpus is committed. The seed files are written by the engine's ignored test
//! `write_the_seed_files_of_garden_panel_follow` into the folder `GARDEN_PANEL_SEEDS` names.
#![no_main]

use libfuzzer_sys::fuzz_target;

#[path = "../src/follow.rs"]
#[allow(dead_code, reason = "the library is the target's and the engine's tests'; the tests use what a run does not")]
mod law;

fuzz_target!(
    // The seeds of the recipes are made before the first input. Then the process holds memory for as long as it runs, so that what an input's edits leave of the model is 256 MiB, as the
    // readers' targets bound a read.
    init: {
        law::prepare();
        std::mem::forget(law::room());
    },
    |data: &[u8]| {
        let _ = law::run(data);
    }
);
