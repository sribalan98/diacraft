//! Pictures and embedded objects that pages and masters name: the rows a part made new needs for them, ODF objects as embeddings, object parts that follow the drawing.

pub(super) mod held_frames;
pub(super) mod object_parts;
pub(super) mod objects;
pub(super) mod page_rows;
mod picture_rows;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/vsdx/src/write/foreign/kani_proofs.rs"]
mod kani_proofs;
