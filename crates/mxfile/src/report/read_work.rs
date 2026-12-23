//! The work a read did, in the units each of its loops walks.

/// The work a read did, in the units each of its loops walks. Every field only grows; [`ReadWork::default`] is all zeros.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReadWork {
    /// Bytes of the file the sniff looked at: at most 64 KiB.
    pub sniff_bytes: u64,
    /// Bytes of XML handed to the parser: the file's own, and each decoded page's.
    pub xml_bytes: u64,
    /// Events the XML parser read, as the container counts them.
    pub xml_events: u64,
    /// Characters of the text of compressed pages that the Base64 step walked.
    pub base64_chars: u64,
    /// Bytes the inflate made, both attempts of a page counted (raw, and zlib after it).
    pub inflated: u64,
    /// Bytes of inflated text that the URI step walked.
    pub uri_bytes: u64,
    /// Bytes of decoded text that the clean walked.
    pub clean_bytes: u64,
    /// Steps of the reader of labels (`html`): the bytes of each label the tokenizer walks, each token, the bytes each piece of text and each attribute it reads decodes and
    /// the look ahead of each `&`, and the bytes of each `style` it parses.
    pub label_steps: u64,
    /// Pages walked.
    pub pages: u64,
    /// Nodes of a page's XML tree that the reader of the cells walked: the children of each element it expanded and the attributes it looked at (`cells`, `file`).
    pub tree_nodes: u64,
    /// Cells visited, once for each pass of the one linear walk that makes the list of a page's cells a tree (`cells`).
    pub cells: u64,
    /// Bytes of JSON text (`vars`, `backgroundImage`) that the reader scanned (`file`).
    pub json_bytes: u64,
    /// Bytes of style strings that the style cache hashed to find a style it had, or the grammar walked to read one it had not (`style`).
    pub style_bytes: u64,
    /// Pieces of style strings (what lies between two `;`, empty ones too) and the keys a named style adds, each applied once for each style the cache reads (`style`).
    pub style_pieces: u64,
    /// Cells of a page that the builder of the model visited, once for each pass it makes over them: the styles, the places and the ids, and the shapes it builds (`model`).
    pub model_cells: u64,
    /// Cells, rows and sections the builder of the model wrote into the shapes it built, counted after each shape is made (`model`).
    pub model_items: u64,
    /// The names tried when a page or a layer is given a name of its own: the name itself, and each `name (2)`, `name (3)` after it that was looked at (`model`).
    pub name_tries: u64,
    /// Bytes of an image that the unwrapping walked (`embed`): the prolog and the root's start tag of an SVG, the bytes its `content` made, the headers of a PNG's chunks and the
    /// text of the chunk that holds the diagram, and the prolog of the text found.
    pub image_bytes: u64,
}

impl ReadWork {
    /// The sum of every unit: what [`Limits::max_read_work`](crate::limits::Limits::max_read_work) holds a read to.
    pub fn total(&self) -> u64 {
        [
            self.sniff_bytes,
            self.xml_bytes,
            self.xml_events,
            self.base64_chars,
            self.inflated,
            self.uri_bytes,
            self.clean_bytes,
            self.pages,
            self.tree_nodes,
            self.cells,
            self.json_bytes,
            self.style_bytes,
            self.style_pieces,
            self.label_steps,
            self.model_cells,
            self.model_items,
            self.name_tries,
            self.image_bytes,
        ]
        .iter()
        .fold(0u64, |sum, n| sum.saturating_add(*n))
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/mxfile/src/report/read_work/tests.rs"]
mod tests;
