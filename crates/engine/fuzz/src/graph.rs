//! The laws of the `graph_open`, `graphml_open` and `mermaid_open` targets, which the engine's tests include (`integration-tests/crates/engine/it/io/formats/dotfile/dot_fuzzed.rs`, `integration-tests/crates/engine/it/io/formats/graphmlfile/graphml_fuzzed.rs`,
//! `integration-tests/crates/engine/it/io/formats/mermaidfile/mermaid_fuzzed.rs`): the first bytes of a file called as a graph is, which say how much of it may be read, and the same bytes opened as a graph. No file is read.

use diacraft_engine::doc::Document;
use diacraft_engine::external::{self, Content, Kind};
use diacraft_engine::import::{Imported, file_limit, probe_length};
use diacraft_engine::{dotfile, graphmlfile, mermaidfile};

#[path = "../../../graphml/fuzz/src/recipe.rs"]
mod recipe;

#[path = "../../../mermaid/fuzz/src/recipe.rs"]
pub mod flowchart;

/// What a reader makes of a file: a drawing, `None` for a file that is another reader's, or the words of a refusal.
type Read = Result<Option<(Document, Imported)>, String>;

/// A reader of files of one name.
struct Reader {
    name: &'static str,
    read: fn(&[u8], &str) -> Read,
}

const DOT: Reader = Reader { name: "graph.gv", read: dotfile::read_unattended };
const GRAPHML: Reader = Reader { name: "graph.graphml", read: graphmlfile::read_unattended };
const MERMAID: Reader = Reader { name: "graph.mmd", read: mermaidfile::read_unattended };

/// The law over `input`: a first byte says how large the file claims to be, in MiB, and whether the rest is the whole file or what stands between a graph's braces.
pub fn graph_open(input: &[u8]) {
    let Some((first, rest)) = input.split_first() else { return };
    DOT.probe(u64::from(*first) << 20, rest);
    if first.is_multiple_of(2) {
        DOT.open(rest);
    } else {
        DOT.open(&[b"digraph g { node [pos=\"9,9\"] ", rest, b" }"].concat());
    }
}

/// The same for GraphML: the rest is the whole file, or a recipe of the format's elements.
pub fn graphml_open(input: &[u8]) {
    let Some((first, rest)) = input.split_first() else { return };
    GRAPHML.probe(u64::from(*first) << 20, rest);
    if first.is_multiple_of(8) {
        GRAPHML.open(rest);
    } else {
        GRAPHML.open(&recipe::spelled(rest));
    }
}

/// The same for a Mermaid flowchart: the rest is the whole text, or its words are the statements of one. The text is pasted too, and a paste gives shapes or text, or is refused in words.
pub fn mermaid_open(input: &[u8]) {
    let Some((first, rest)) = input.split_first() else { return };
    MERMAID.probe(u64::from(*first) << 16, rest);
    let text = if first.is_multiple_of(8) { rest.to_vec() } else { flowchart::chart(rest) };
    MERMAID.open(&text);
    match external::read(Kind::Text, &text) {
        Ok(external::Read::Content(pasted)) => assert!(matches!(pasted.content, Content::Shapes(_) | Content::Text(_))),
        Ok(_) => {}
        Err(words) => assert!(!words.is_empty() && words.chars().count() <= 400, "{words}"),
    }
}

impl Reader {
    /// However the file starts, it may hold at least what its reader takes, and the look at it is short.
    fn probe(&self, size: u64, start: &[u8]) {
        let Some(most) = file_limit(self.name, b"") else { panic!("a graph's name tells its reader") };
        let length = probe_length(self.name, size);
        assert!(length <= 64 * 1024 && (length == 0) == (size <= most));
        let head = start.get(..length).unwrap_or(start);
        assert!(file_limit(self.name, head).is_none_or(|limit| limit >= most));
    }

    /// The file is refused in words, or is a drawing whose every connector is glued to shapes it holds.
    fn open(&self, bytes: &[u8]) {
        match (self.read)(bytes, self.name) {
            Ok(Some((doc, imported))) => {
                assert!(doc.validate().is_ok(), "a drawing that breaks the model");
                for page in doc.pages.iter() {
                    let ids: std::collections::HashSet<u32> = page.shapes.iter().map(|shape| shape.id).collect();
                    assert_eq!(ids.len(), page.shapes.len(), "two shapes of one id");
                    assert!(
                        page.connects.iter().all(|glue| ids.contains(&glue.from_sheet) && ids.contains(&glue.to_sheet)),
                        "glue to a shape that is not there"
                    );
                }
                assert!(diacraft_engine::import::what_changed(&imported).iter().all(|said| !said.is_empty()));
            }
            Ok(None) => assert!(bytes.starts_with(b"PK"), "a graph's name and no package"),
            Err(words) => assert!(!words.is_empty() && words.chars().count() <= 400, "{words}"),
        }
    }
}
