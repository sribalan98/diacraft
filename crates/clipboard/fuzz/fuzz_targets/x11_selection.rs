//! `cargo fuzz run x11_selection`: any bytes as what an X server and the other programs on it send our clipboard (`fuzz/src/lib.rs` says how they are read).
//!
//! The properties: nothing panics; every operation ends (the server's events run out); a read gives at most its cap and a listing at most 256 names; no piece
//! larger than the server takes is put in a property; text in the systems' forms keeps its lines and holds no NUL or lone CR.
//!
//! The recipe of a run by hand is in `docs/testing.md` ("How a target is run by hand"); no corpus is committed.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| diacraft_clipboard_fuzz::x11_selection(data));
