//! The text of a label written in HTML: its tags are taken out, and what ends a line of the page ends a paragraph.
//!
//! The text is gone through once, from its start to its end.

use std::borrow::Cow;

use diacraft_container::entity;

/// Elements whose end ends a paragraph.
const BLOCKS: [&str; 12] = ["p", "div", "li", "tr", "h1", "h2", "h3", "h4", "h5", "h6", "table", "ul"];

/// Elements whose text is not shown.
const UNSHOWN: [&str; 4] = ["head", "style", "script", "title"];

/// The text so far, with each run of white space one space, and none at the ends of a line.
#[derive(Default)]
struct Shown {
    text: String,
    /// White space was passed since the last character of the line.
    gap: bool,
}

impl Shown {
    fn add(&mut self, raw: &str) {
        let text: Cow<'_, str> = entity::unescape(raw);
        for c in text.chars() {
            // A space that does not break is a character like any other.
            if c.is_ascii_whitespace() {
                self.gap = true;
                continue;
            }
            if self.gap && !self.at_line_start() {
                self.text.push(' ');
            }
            self.gap = false;
            self.text.push(c);
        }
    }

    fn at_line_start(&self) -> bool {
        self.text.is_empty() || self.text.ends_with('\n')
    }

    fn end_line(&mut self) {
        self.text.push('\n');
        self.gap = false;
    }

    /// Ends the line unless it has just ended, as one element that ends inside another does.
    fn end_block(&mut self) {
        if !self.at_line_start() {
            self.end_line();
        }
        self.gap = false;
    }

    fn finish(mut self) -> String {
        while self.text.ends_with('\n') {
            self.text.pop();
        }
        self.text
    }
}

pub(super) fn is_html(text: &str) -> bool {
    const START: &str = "<html>";
    text.trim_start().get(..START.len()).is_some_and(|start| start.eq_ignore_ascii_case(START))
}

/// The text of `html`, its paragraphs apart at line ends.
pub(super) fn text(html: &str) -> String {
    let mut shown = Shown::default();
    // The element whose text is passed over, until it ends.
    let mut passing: Option<&str> = None;
    let mut rest = html;
    while let Some(at) = rest.find('<') {
        let (before, tag) = rest.split_at(at);
        if passing.is_none() {
            shown.add(before);
        }
        if let Some(comment) = tag.strip_prefix("<!--") {
            // A comment that does not end takes the rest.
            rest = comment.find("-->").and_then(|end| comment.get(end + 3..)).unwrap_or_default();
            continue;
        }
        let Some(end) = tag.find('>') else {
            // No tag ends from here on, so the rest is text.
            if passing.is_none() {
                shown.add(tag);
            }
            return shown.finish();
        };
        let inside = tag.get(1..end).unwrap_or_default();
        rest = tag.get(end + 1..).unwrap_or_default();
        let (closes, inside) = inside.strip_prefix('/').map_or((false, inside), |inside| (true, inside));
        let name = inside.split(|c: char| c.is_whitespace() || c == '/').next().unwrap_or_default();
        let is = |known: &&&str| name.eq_ignore_ascii_case(known);
        match passing {
            Some(passed) => {
                if closes && name.eq_ignore_ascii_case(passed) {
                    passing = None;
                }
            }
            None if !closes => {
                passing = UNSHOWN.iter().find(is).copied();
                if name.eq_ignore_ascii_case("br") {
                    shown.end_line();
                } else if BLOCKS.iter().any(|known| is(&known)) {
                    shown.end_block();
                }
            }
            None if BLOCKS.iter().any(|known| is(&known)) => shown.end_block(),
            None => {}
        }
    }
    if passing.is_none() {
        shown.add(rest);
    }
    shown.finish()
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/graphml/src/label/html/tests.rs"]
mod tests;
