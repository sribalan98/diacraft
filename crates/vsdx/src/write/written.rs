//! The result of a save.

use std::fmt;

use diacraft_doc::Document;

use super::Carried;
use crate::report::ReadReport;

/// The result of a save.
pub struct Written {
    /// The package.
    pub bytes: Vec<u8>,
    /// The document as reading `bytes` gives it: the baseline for the next save.
    pub document: Document,
    /// What reading `bytes` said.
    pub read_back: ReadReport,
    /// What was odd about the save, in words.
    pub warnings: Vec<String>,
    /// The parts that were written (new bytes) and existed before; the parts that are new; the parts that were taken out. Names, with the slash.
    pub rewritten: Vec<String>,
    pub added: Vec<String>,
    pub removed: Vec<String>,
    /// How many parts are the original's, byte for byte.
    pub kept: usize,
    /// The parts of the macro project that were left out at the caller's choice ([`WriteOptions::drop_macros`](crate::write::WriteOptions::drop_macros)): names, with the slash. Empty
    /// when nothing was dropped.
    pub macros_dropped: Vec<String>,
    /// What the file carries of the other format's data (the save note says it).
    pub carried: Carried,
    /// **The parts of the other format that this save wrote as real VSDX**: the files of the objects it wrote as embeddings, by the name the model has them (`Object 1`), in the model's
    /// order. The file holds each object once, as an embedding, and the model the caller saved still holds the part it was written from. A caller that saves into this file again gives the writer the
    /// model without these parts: the writer judges what rides by comparing the model with the file, and would find a part riding that the file does not carry, and write the object a second time
    /// in DiaCraft's own part. Empty when no object was written as an embedding.
    pub natively: Vec<std::sync::Arc<str>>,
    /// The file that was read holds a data list DiaCraft could not read, and this save left it out of the file it made. A caller that saves over that file refuses the save.
    pub unread_data_left_out: bool,
    /// **The drawing a save into a file wrote, where the writer gave it forms of its own**: the caller's with the page names the program that opens the file keeps, the language cells as
    /// the files hold them and the unit of a text cell. It is what a check of the file compares the file with. `None` when the writer wrote the drawing as it was given,
    /// and for a file written from the model alone, whose caller asks for these forms before it writes.
    pub as_written: Option<Document>,
}

impl fmt::Debug for Written {
    /// The sizes and the part lists, not the package or the document.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Written")
            .field("bytes", &self.bytes.len())
            .field("warnings", &self.warnings)
            .field("rewritten", &self.rewritten)
            .field("added", &self.added)
            .field("removed", &self.removed)
            .field("kept", &self.kept)
            .field("macros_dropped", &self.macros_dropped)
            .field("carried", &self.carried)
            .finish()
    }
}
