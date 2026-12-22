//! What the reader keeps beside the cells for a later save: a shape's held values with their stamps (`held.rs`), what a style stated of its text
//! (`spelled.rs`), the document's own ODF data (`odfdoc.rs`), the package's entries and small parts (`keep.rs`), what containers hold that no field
//! reads (`unread.rs`), a stale link's inherited rows (`links.rs`) with the outputs it is judged by (`outputs.rs`), and the reader's answer to
//! whether it reads an attribute's text (`readback.rs`). `docs/diacraft-format.md` 3.15 says where each piece is held in the model.

pub(super) mod held;
pub(super) mod keep;
pub(super) mod links;
pub(super) mod odfdoc;
pub(super) mod outputs;
pub(crate) mod readback;
pub(super) mod spelled;
pub(super) mod unread;
