//! The data crate's root holds no Kani harness. Each harness is in the mirror file of the module it proves: the CSV writer's guard against a cell
//! read as a formula and its reading of a plain number, the delimiter of a text file and its Windows-1252 reading, a
//! table's number formats, and a column's letters and a cell's address. Run them with `cargo xtask kani` (`docs/proofs.md`, "Run them").
