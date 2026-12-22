//! `cargo fuzz run convert_metafile`: Convert to Group of a picture whose bytes are the input's, or a metafile made of the records it spells (`fuzz/src/convert.rs` says how).
//!
//! The properties: nothing panics; the call is refused in words or gives a drawing the model accepts, within the most shapes of a call. No file is read.
//!
//! The recipe of a run by hand is in `docs/testing.md` ("How a target is run by hand"); no corpus is committed.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| diacraft_engine_fuzz::convert::convert_metafile(data));
