//! Help Markdown: the types of a parsed topic, and `parse`.
//!
//! A topic is a header ([`crate::header`]) and a body of blocks (headings, paragraphs, lists of two levels, a note, a code block, a table, a picture) whose text holds
//! emphasis, code and links. The whole format is in the README of the help tree; here is what a read gives. [`parse`] never panics and never reads more than the caps
//! allow: a topic that breaks a rule of the format still reads (what breaks a rule is read as plainly as it can be) and comes back with its [`Problem`]s, each with a
//! line, so that one parser serves the checker (any problem fails) and the program (a topic that cannot be read is skipped, the rest are shown).

mod block;
mod topic;

pub use block::{Block, CodeLang, Item, List, Text};
pub use topic::{Doc, Topic};

use crate::chord::Chord;
use crate::header;
use crate::{Code, MAX_LINE_BYTES, MAX_TOPIC_BYTES, Problem, inline};

/// A piece of a run of text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Span {
    /// Plain text.
    Text(String),
    /// `**strong**`.
    Strong(Vec<Span>),
    /// `*emphasis*`.
    Em(Vec<Span>),
    /// `` `code` ``.
    Code(String),
    /// `[text](target)`.
    Link {
        /// Where it goes.
        target: Target,
        /// What it says.
        text: Vec<Span>,
    },
}

/// Where a link goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// `topic:id` or `topic:id#anchor`.
    Topic {
        /// The topic.
        id: String,
        /// The place in it.
        anchor: Option<String>,
    },
    /// `#anchor`: a place in this topic.
    Anchor(String),
    /// `ctl:ControlId`.
    Control(String),
    /// `cmd:command.id`.
    Command(String),
    /// `key:Cmd+Shift+Z`.
    Key(Chord),
    /// A web address on an allowed site (the only way to make one is to read a link, which refuses the rest).
    Web(String),
}

/// What reading a topic gave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parsed {
    /// The topic, with what could be read.
    pub topic: Topic,
    /// What broke a rule, in the order it was found, at most [`crate::MAX_PROBLEMS`].
    pub problems: Vec<Problem>,
}

/// Reads a topic. A file over the cap, a line over the cap, a header over the cap or with no usable `id` and `title`, and a file with no header are refused; anything else
/// reads, with its problems.
///
/// ```
/// use diacraft_help::{Block, Span, Target, parse};
///
/// let src = "---\nid: demo\ntitle: Demo\nsummary: A demo.\nkeywords: demo\nsite: no\n---\n## Start\n\nSee [help](topic:use-help) and press [Back](key:Alt+Left).\n";
/// let parsed = parse(src).unwrap();
/// assert!(parsed.problems.is_empty());
/// assert!(matches!(parsed.topic.doc.blocks.first(), Some(Block::Heading { anchor, .. }) if anchor == "start"));
/// let links = parsed.topic.links();
/// assert!(matches!(links.first(), Some((_, Target::Topic { id, .. })) if id == "use-help"));
/// assert!(matches!(parsed.topic.doc.blocks.get(1), Some(Block::Para(t)) if matches!(t.spans.first(), Some(Span::Text(_)))));
/// ```
pub fn parse(src: &str) -> Result<Parsed, Problem> {
    if src.len() > MAX_TOPIC_BYTES {
        return Err(Problem::new(0, Code::TopicTooLarge, ""));
    }
    if let Some((n, _)) = src.lines().enumerate().find(|(_, l)| l.len() > MAX_LINE_BYTES) {
        return Err(Problem::new(n + 1, Code::LineTooLong, ""));
    }
    let mut problems = Vec::new();
    let (header, body, body_line) = header::read(src, &mut problems)?;
    let doc = crate::block::parse_body(body, body_line, &mut problems);
    Ok(Parsed { topic: Topic { header, body: body.to_owned(), doc }, problems })
}

/// Reads the inline source `source`, which is on line `line`: its spans, with each problem put in `problems` at that line.
pub fn parse_inlines(source: &str, line: usize, problems: &mut Vec<Problem>) -> Vec<Span> {
    let (spans, diags) = inline::parse(source);
    for d in diags {
        crate::report(problems, line, d.code, &d.detail);
    }
    spans
}

/// The anchor of a heading's text: its ASCII letters and digits in lowercase, the runs of anything else as one dash, no dash at either end, at most 64 bytes.
pub fn slug(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
        if out.len() >= 64 {
            break;
        }
    }
    out.truncate(64);
    while out.ends_with('-') {
        out.pop();
    }
    out
}
