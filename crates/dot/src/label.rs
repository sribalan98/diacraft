//! Labels, read into paragraphs: escaped strings, the labels of records and HTML-like labels.
//!
//! A label is built a character at a time into a [`Sink`], which stops at the most a label shows ([`MAX_LABEL_CHARS`]): a label that names a long name a thousand times never builds the
//! longer text.

mod escape;
mod html;
mod record;
mod sink;

use crate::graph::Value;
use crate::port::compass_name;

pub(crate) use escape::Names;
use sink::Sink;

#[cfg(doc)]
use crate::limits::MAX_LABEL_CHARS;

/// How a paragraph's lines stand.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    Left,
    #[default]
    Centre,
    Right,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Paragraph {
    pub align: Align,
    pub text: String,
}

/// How a label was written.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Form {
    #[default]
    Plain,
    Record,
    Html,
}

/// A label, read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Label {
    pub paragraphs: Vec<Paragraph>,
    pub form: Form,
    /// Whether the text was cut at the most a label shows.
    pub cut: bool,
    /// The ports of the label whose names are compass points.
    pub(crate) ports: Vec<&'static str>,
    /// How many pictures an HTML-like label asks for. None is opened.
    pub(crate) pictures: u64,
    /// How many bytes of an HTML-like label the reader looked at, searches included: the tests and the fuzz target hold it to the label's length.
    pub looked: usize,
}

impl Label {
    fn port(&mut self, name: &str) {
        if let Some(name) = compass_name(name.trim())
            && !self.ports.contains(&name)
        {
            self.ports.push(name);
        }
    }

    fn filled(mut self, sink: Sink) -> Label {
        (self.paragraphs, self.cut) = sink.finish();
        self
    }
}

/// A label that is text, or HTML-like text when it was written as an HTML string.
pub(crate) fn read(value: &Value, names: &Names<'_>) -> Label {
    if value.html {
        return html::read(&value.text);
    }
    let mut sink = Sink::default();
    escape::expand(&value.text, names, &mut sink);
    Label::default().filled(sink)
}

/// The label of a node that shows its name.
pub(crate) fn read_name(name: &str) -> Label {
    let mut sink = Sink::default();
    escape::show_name(name, &mut sink);
    Label::default().filled(sink)
}

/// The label of a `record` node: each field is a paragraph, or more.
pub(crate) fn read_record(value: &Value, names: &Names<'_>) -> Label {
    if value.html {
        return html::read(&value.text);
    }
    record::read(&value.text, names)
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/dot/src/label/tests.rs"]
mod tests;
