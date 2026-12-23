//! Kani proof harnesses for the PDF writer. Run with `cargo xtask kani` (`docs/proofs.md`, "Run them").
//!
//! **Harnesses beside their private functions**, each in its file's own `kani_proofs` module: the greys of a soft mask, one laid over another (`target::soft::over`) and a
//! gradient's stops made opaque (`target::soft::for_mask`), and the size of the picture of a blur and the count of its samples (`Grid::covering`, `most_samples_covering`), in
//! `target/soft/kani_proofs.rs`.
