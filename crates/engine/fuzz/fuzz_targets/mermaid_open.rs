//! `cargo fuzz run mermaid_open`: any bytes as a file called as a Mermaid file is, and as a pasted text (`fuzz/src/graph.rs` says how they are read).
//!
//! The properties: nothing panics; the look at a file's first bytes is short and never gives it less than its reader takes; a text is refused in words or is a drawing the model accepts, with
//! its connectors glued to its own shapes. No file is read.
//!
//! The recipe of a run by hand is in `docs/testing.md` ("How a target is run by hand"); no corpus is committed.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| diacraft_engine_fuzz::graph::mermaid_open(data));
