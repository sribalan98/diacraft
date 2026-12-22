//! What is taken away before the parse: a byte order mark, front matter, directives and comment lines.
//!
//! [`Preface`] gives the lines that are left one at a time, so that finding a header looks at no more of a text than it needs to. [`Source`] joins them for the parser and keeps the line each
//! had in the text as it was given.

mod lines;
mod source;

use crate::error::{Error, Refusal};

use lines::Lines;
pub(crate) use source::Source;

/// The lines of a text that the parser reads.
pub(crate) struct Preface<'a> {
    lines: Lines<'a>,
    is_begun: bool,
    /// The top-level keys of the front matter.
    keys: Vec<&'a str>,
    /// The first word of each directive.
    directives: Vec<&'a str>,
}

impl<'a> Preface<'a> {
    pub(crate) fn new(text: &'a str) -> Preface<'a> {
        let lines = Lines { rest: Some(text.strip_prefix('\u{feff}').unwrap_or(text)), number: 0 };
        Preface { lines, is_begun: false, keys: Vec::new(), directives: Vec::new() }
    }

    /// The next line that is not taken away, and its number from 1.
    pub(crate) fn next_line(&mut self) -> Result<Option<(&'a str, u32)>, Error> {
        loop {
            let Some(mut line) = self.lines.next() else { return Ok(None) };
            if !std::mem::replace(&mut self.is_begun, true) && is_fence(line) {
                self.front_matter()?;
                continue;
            }
            let mut held_directive = false;
            while let Some(directive) = line.trim_start().strip_prefix("%%{") {
                line = self.directive(directive)?;
                held_directive = true;
            }
            let is_comment = line.trim_start().starts_with("%%");
            if !is_comment && !(held_directive && line.trim().is_empty()) {
                return Ok(Some((line, self.lines.number)));
            }
        }
    }

    /// Passes front matter whose first line was taken, and keeps its top-level keys. Its YAML is not read.
    fn front_matter(&mut self) -> Result<(), Error> {
        let opened = self.lines.number;
        for line in self.lines.by_ref() {
            if is_fence(line) {
                return Ok(());
            }
            let key = line.split_once(':').map(|(key, _)| key.trim_end());
            if let Some(key) = key.filter(|key| !key.is_empty() && !key.starts_with([' ', '\t', '#', '-'])) {
                self.keys.push(key);
            }
        }
        Err(refused(opened, "the front matter that starts with three dashes is not closed by another line of three dashes"))
    }

    /// Passes a directive that `start` is the rest of the first line of. → what follows it on its last line.
    fn directive(&mut self, start: &'a str) -> Result<&'a str, Error> {
        let opened = self.lines.number;
        let mut word = "";
        let mut line = start;
        loop {
            if word.is_empty() {
                let words = line.trim_start();
                word = words.get(..words.find(|c: char| !c.is_alphanumeric() && c != '_').unwrap_or(words.len())).unwrap_or_default();
            }
            if let Some((_, after)) = line.split_once("}%%") {
                self.directives.push(word);
                return Ok(after);
            }
            line = self.lines.next().ok_or_else(|| refused(opened, "a directive that starts with %%{ is not closed by }%%"))?;
        }
    }
}

/// The line that opens front matter, and the one that closes it.
fn is_fence(line: &str) -> bool {
    line.trim() == "---"
}

fn refused(line: u32, words: &str) -> Error {
    Refusal::syntax(0, words).placed_at(line)
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/mermaid/src/preface/tests.rs"]
mod tests;
