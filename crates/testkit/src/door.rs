//! Hostile-file sweeps for the test run: deterministic mutants of a few seeds for each format, each put through the reader and the rest of the
//! program, within a budget.
//!
//! A format's test file builds a [`run::Door`] from its [`seeds`] and a [`pipeline`] and calls [`run::sweep`]. [`mutate`] makes the mutants, from the
//! numbers of [`rng`], with [`zipfile`] for archives and [`xml`] for the text of a part. docs/testing.md, "Hostile-file sweeps", says why the sweeps
//! exist, what a case goes through and how to replay one.

pub mod mutate;
pub mod pipeline;
pub mod rng;
pub mod run;
pub mod seeds;
pub mod xml;
pub mod zipfile;

pub use mutate::{Class, Group, Mutant};
pub use pipeline::{Outcome, Passed, document_door, engine_door, engine_move_and_save};
pub use run::{Config, Door, Report, assert_every_class_is_made, sweep};
pub use seeds::Seed;
