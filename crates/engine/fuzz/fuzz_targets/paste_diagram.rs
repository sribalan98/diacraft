//! `cargo fuzz run paste_diagram`: a diagram's XML and a scene's JSON in the forms a paste takes them, their first parts put before the fuzzer's bytes
//! (`fuzz/src/lib.rs` says which, and how they are read).
//!
//! The properties: nothing panics; the shapes a paste makes read back from the clipboard's format within a copy's caps; text, pictures and lists keep the laws
//! of `paste_data`. No file is read and nothing is fetched.
//!
//! The recipe of a run by hand is in `docs/testing.md` ("How a target is run by hand"); no corpus is committed.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| diacraft_engine_fuzz::paste_diagram(data));
