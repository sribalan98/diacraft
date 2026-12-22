//! The tests of `diacraft-native`: the package a `.diacraft` file is. One module for each concern of the plan's step 1; every package is built by this
//! code, from the public specification, and no file here is one another program made. Tests may unwrap and panic.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, reason = "the helper functions of an integration test are not cfg(test) code")]
#![forbid(unsafe_code)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "the tests cast sizes and counts bounded by the native limits, and small test vectors"
)]

mod blobs;
mod capacity;
mod cost;
mod determinism;
mod door;
mod formula_glue;
mod fragment;
mod hostile;
mod lazy;
mod ledger_cost;
mod memory;
mod old_namespace;
mod package;
mod par_read;
mod par_write;
mod review;
mod room;
mod sniff;
mod state;
mod util;
mod vectors;
mod versions;
use diacraft_testkit_base::zip as zipbuild;
