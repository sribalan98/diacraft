//! `cargo fuzz run dictionary_pair`: any `.aff` and `.dic` bytes through the bytes interface, then a check and a suggestion with the dictionary they
//! make.
//!
//! How the input is read and the properties it is held to are the library's (`src/lib.rs`), which the crate's tests include.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| diacraft_proof_fuzz::dictionary_pair(data));
