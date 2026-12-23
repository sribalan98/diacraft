//! `cargo fuzz run paste_data`: any bytes as a format another program puts on the clipboard (`fuzz/src/lib.rs` says how they are read).
//!
//! The properties: nothing panics; text is within a label's bounds with no control characters but line feeds and tabs; a picture is within the budgets; a
//! list of files names paths of this computer alone. No file is read.
//!
//! The recipe of a run by hand is in `docs/testing.md` ("How a target is run by hand"); no corpus is committed.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| diacraft_engine_fuzz::paste_data(data));
