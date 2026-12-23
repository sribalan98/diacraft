//! A block of a topic.

use super::Span;

/// A block of a topic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    /// `##` or `###`.
    Heading {
        /// 2 or 3.
        level: u8,
        /// The heading's text.
        text: Text,
        /// Its anchor.
        anchor: String,
    },
    /// A paragraph.
    Para(Text),
    /// A list.
    List(List),
    /// A note.
    Note(Text),
    /// A code block.
    Code {
        /// Its language.
        lang: CodeLang,
        /// Its text, as written.
        text: String,
    },
    /// A table.
    Table {
        /// The header row.
        header: Vec<Text>,
        /// The rows.
        rows: Vec<Vec<Text>>,
    },
    /// A picture.
    Picture {
        /// Its alt text.
        alt: String,
        /// The hashed picture's name.
        name: String,
        /// Its line in the file.
        line: usize,
    },
}

/// The language of a code block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodeLang {
    /// Plain text.
    Text,
    /// A shell command.
    Sh,
    /// JSON.
    Json,
}

/// A run of text as written and as spans.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Text {
    /// The inline source: the lines joined with one space and trimmed. The key of the text's translation.
    pub source: String,
    /// The source read.
    pub spans: Vec<Span>,
    /// The line of the file the text starts at (0 for a text made by hand).
    pub line: usize,
}

/// One item of a list, and the list nested in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    /// The item's text.
    pub text: Text,
    /// The list under it (items of a nested list have none: a list has two levels).
    pub sub: Option<List>,
}

/// A list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct List {
    /// Numbered, else bulleted.
    pub ordered: bool,
    /// The items.
    pub items: Vec<Item>,
}

impl Block {
    /// Every run of text of the block, in order: a heading's, a paragraph's, each item's and nested item's, a note's, the cells of a table. Code and pictures have none.
    pub fn texts(&self) -> Vec<&Text> {
        let mut out = Vec::new();
        match self {
            Block::Heading { text, .. } | Block::Para(text) | Block::Note(text) => out.push(text),
            Block::List(list) => {
                for item in &list.items {
                    out.push(&item.text);
                    out.extend(item.sub.iter().flat_map(|s| s.items.iter().map(|i| &i.text)));
                }
            }
            Block::Table { header, rows } => {
                out.extend(header.iter());
                out.extend(rows.iter().flatten());
            }
            Block::Code { .. } | Block::Picture { .. } => {}
        }
        out
    }
}
