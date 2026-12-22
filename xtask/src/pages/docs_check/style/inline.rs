//! Takes the Markdown marks out of a piece of text, so that what is left is the words a reader sees.

/// A character that marks the place of a code span while the marks are taken from the text around it.
const SPAN_START: char = '\u{e000}';
/// A character that ends the mark of a code span.
const SPAN_END: char = '\u{e001}';

/// A part of a text, as its backticks cut it.
#[derive(Debug, Clone, Copy)]
pub(super) enum Piece<'a> {
    /// Text outside a code span, with the backticks that close no span.
    Text(&'a str),
    /// What a code span holds, without the backticks around it, and the number of backticks on each side.
    Span { body: &'a str, backticks: usize },
}

/// The text as a reader sees it: no images, link targets, HTML tags, bold marks, backticks or stray stars, with one space
/// between words.
pub fn clean(text: &str) -> String {
    tidy(&drop_marks(text).replace('`', ""))
}

/// [`clean`] of the text with its backticks kept, so that its code spans can be told.
pub fn clean_keeping_code(text: &str) -> String {
    tidy(&drop_marks(text))
}

/// [`clean`] of the text with its code spans taken out first.
pub fn without_code(text: &str) -> String {
    clean(&drop_code_spans(text))
}

/// The text cut into its code spans and what stands between them. A span runs from a run of backticks to the next run of the
/// same length.
pub(super) fn pieces(text: &str) -> Vec<Piece<'_>> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('`') {
        out.push(Piece::Text(before));
        let body = after.trim_start_matches('`');
        let run = 1 + after.len() - body.len();
        match closing_run(body, run) {
            Some(end) => {
                out.push(Piece::Span { body: body.get(..end).unwrap_or_default(), backticks: run });
                rest = body.get(end + run..).unwrap_or_default();
            }
            None => {
                // The run opens nothing, so it stays text.
                out.push(Piece::Text(rest.get(before.len()..before.len() + run).unwrap_or_default()));
                rest = body;
            }
        }
    }
    out.push(Piece::Text(rest));
    out
}

/// Takes out the images, link targets, HTML tags and bold marks outside the code spans.
fn drop_marks(text: &str) -> String {
    let (protected, spans) = protect_spans(text);
    let mut t = drop_images(&protected);
    t = autolinks(&t);
    for _ in 0..2 {
        // Twice: a link's text may hold a link.
        t = unlink(&t);
    }
    restore_spans(&drop_tags(&t).replace("**", ""), &spans)
}

/// Replaces each code span with a mark no character of the text is, and returns the spans to put back.
fn protect_spans(text: &str) -> (String, Vec<String>) {
    let mut out = String::with_capacity(text.len());
    let mut spans = Vec::new();
    for piece in pieces(text) {
        match piece {
            Piece::Text(part) => {
                for c in part.chars() {
                    if c == SPAN_START || c == SPAN_END {
                        out.push(SPAN_START);
                    }
                    out.push(c);
                }
            }
            Piece::Span { body, backticks } => {
                out.push(SPAN_START);
                out.push_str(&spans.len().to_string());
                out.push(SPAN_END);
                let fence = "`".repeat(backticks);
                spans.push(format!("{fence}{body}{fence}"));
            }
        }
    }
    (out, spans)
}

/// Puts each code span back in place of its mark.
fn restore_spans(text: &str, spans: &[String]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c != SPAN_START {
            out.push(c);
            continue;
        }
        match chars.peek().copied() {
            Some(SPAN_START) => {
                chars.next();
                out.push(SPAN_START);
            }
            Some(SPAN_END) => {
                chars.next();
                out.push(SPAN_END);
            }
            Some(next) if next.is_ascii_digit() => {
                let mut digits = String::new();
                while let Some(&d) = chars.peek() {
                    if !d.is_ascii_digit() {
                        break;
                    }
                    digits.push(d);
                    chars.next();
                }
                if chars.peek() == Some(&SPAN_END) {
                    chars.next();
                }
                match digits.parse::<usize>().ok().and_then(|index| spans.get(index)) {
                    Some(span) => out.push_str(span),
                    None => {
                        out.push(SPAN_START);
                        out.push_str(&digits);
                    }
                }
            }
            _ => out.push(SPAN_START),
        }
    }
    out
}

/// Takes out the stray stars and the escapes of `|`, and leaves one space between words.
fn tidy(text: &str) -> String {
    let t = drop_stray_stars(text).replace("\\|", "|");
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Takes out `![text](address)`.
fn drop_images(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once("![") {
        match after.split_once(']').and_then(|(_, tail)| tail.strip_prefix('(')).and_then(|tail| tail.split_once(')')) {
            Some((_, next)) => {
                out.push_str(before);
                rest = next;
            }
            None => {
                out.push_str(before);
                out.push_str("![");
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Turns `<http...>` into the one word `URL`.
fn autolinks(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('<') {
        out.push_str(before);
        match after.split_once('>') {
            Some((inside, next)) if inside.starts_with("http://") || inside.starts_with("https://") => {
                out.push_str("URL");
                rest = next;
            }
            _ => {
                out.push('<');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Turns `[text](address)` and `[text][name]` into `text`.
fn unlink(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('[') {
        out.push_str(before);
        let link = after.split_once(']').and_then(|(label, tail)| {
            let next = tail.strip_prefix('(').and_then(|t| t.split_once(')')).or_else(|| tail.strip_prefix('[').and_then(|t| t.split_once(']')))?;
            Some((label, next.1))
        });
        match link {
            Some((label, next)) => {
                out.push_str(label);
                rest = next;
            }
            None => {
                out.push('[');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Turns each `<...>` with something in it into a space.
fn drop_tags(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('<') {
        out.push_str(before);
        match after.split_once('>') {
            Some((inside, next)) if !inside.is_empty() => {
                out.push(' ');
                rest = next;
            }
            _ => {
                out.push('<');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Takes out each `*` that does not sit between two letters or digits.
fn drop_stray_stars(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut previous = ' ';
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        let next = chars.peek().copied().unwrap_or(' ');
        if c != '*' || (previous.is_ascii_alphanumeric() && next.is_ascii_alphanumeric()) {
            out.push(c);
        }
        previous = c;
    }
    out
}

/// Takes out each code span, leaving a space in its place.
fn drop_code_spans(text: &str) -> String {
    pieces(text).iter().map(|piece| if let Piece::Text(t) = *piece { t } else { " " }).collect()
}

/// Where the next run of exactly `run` backticks starts.
fn closing_run(body: &str, run: usize) -> Option<usize> {
    let mut from = 0;
    while let Some(found) = body.get(from..).and_then(|b| b.find('`')) {
        let start = from + found;
        let tail = body.get(start..).unwrap_or_default();
        let length = tail.len() - tail.trim_start_matches('`').len();
        if length == run {
            return Some(start);
        }
        from = start + length.max(1);
    }
    None
}

#[cfg(test)]
#[path = "../../../../../unit-tests/xtask/src/pages/docs_check/style/inline/tests.rs"]
mod tests;
