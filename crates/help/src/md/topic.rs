//! A parsed topic.

use crate::header::Header;

use super::{Block, Span, Target};

/// A parsed topic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Topic {
    /// The header.
    pub header: Header,
    /// The body as written, after the header.
    pub body: String,
    /// The body as blocks.
    pub doc: Doc,
}

/// The blocks of a topic.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Doc {
    /// The blocks, in order.
    pub blocks: Vec<Block>,
    /// Whether blocks past the cap were dropped.
    pub cut_short: bool,
}

impl Topic {
    /// Every link of the topic with the line of the text it is in, in order.
    pub fn links(&self) -> Vec<(usize, &Target)> {
        fn walk<'t>(spans: &'t [Span], line: usize, out: &mut Vec<(usize, &'t Target)>) {
            for span in spans {
                match span {
                    Span::Strong(inner) | Span::Em(inner) => walk(inner, line, out),
                    Span::Link { target, text } => {
                        out.push((line, target));
                        walk(text, line, out);
                    }
                    Span::Text(_) | Span::Code(_) => {}
                }
            }
        }
        let mut out = Vec::new();
        for block in &self.doc.blocks {
            for text in block.texts() {
                walk(&text.spans, text.line, &mut out);
            }
        }
        out
    }

    /// The anchors of the topic's headings, in order.
    pub fn anchors(&self) -> Vec<&str> {
        self.doc.blocks.iter().filter_map(|b| if let Block::Heading { anchor, .. } = b { Some(anchor.as_str()) } else { None }).collect()
    }
}
