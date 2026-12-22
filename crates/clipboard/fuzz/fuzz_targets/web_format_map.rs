//! `cargo fuzz run web_format_map`: any bytes as the web custom format map another program puts on the clipboard (`fuzz/src/lib.rs` says how they are read).
//!
//! The properties: nothing panics; a map past its cap finds nothing; a number found is one of the numbered formats, and the map written for it finds it again.
//!
//! The recipe of a run by hand is in `docs/testing.md` ("How a target is run by hand"); no corpus is committed.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| diacraft_clipboard_fuzz::web_format_map(data));
