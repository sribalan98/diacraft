//! `cargo fuzz run model_open`: any bytes as a file called as a BPMN model is (`fuzz/src/model.rs` says how they are read).
//!
//! The properties: nothing panics; the look at a file's first bytes is short and never gives it less than its reader takes; a file is refused in words or is a drawing the model accepts, with
//! its connectors glued to its own shapes. No file is read.
//!
//! The recipe of a run by hand is in `docs/testing.md` ("How a target is run by hand"); no corpus is committed.
#![no_main]

use libfuzzer_sys::fuzz_target;

#[path = "../src/model.rs"]
mod model;

fuzz_target!(|data: &[u8]| model::model_open(data));
