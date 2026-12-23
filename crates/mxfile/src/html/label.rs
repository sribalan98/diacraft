//! The walk of a label's tokens into paragraphs of runs (S-R24 to S-R27).
//!
//! [`read_html`] keeps a stack of the open elements (at most `max_label_depth`, each with the format it gives its text) and builds the paragraphs as the text
//! comes; [`read_plain`] reads a label that is not HTML as it stands. What each element does is the table of S-R25. Beyond the table, the walk reads a label as a
//! browser shows it, so that a label reads as it looks: white space collapsed, no line of its own for a `br` at the end of a block, elements HTML lets a page leave
//! open ended, and no first line feed in a `pre` (the `Builder` methods say how). A tag past the depth cap is not followed, and its text is the element's it is in.
//!
//! **The budget.** Every pass charges its steps before it runs ([`Unit::LabelSteps`]); see the module [`html`](super).

mod builder;
mod el;
mod line_feeds;
use super::{Label, Options, warn};
use crate::error::DrawioError;
use crate::report::{Reading, Unit};
use builder::Builder;
use el::El;

/// `text` cut at `max` bytes, back to a character, with the work of reading it charged and a label past the cap noted.
fn bounded<'t>(text: &'t str, opts: &Options<'_>, reading: &mut Reading<'_>) -> Result<&'t str, DrawioError> {
    let max = reading.limits.max_label_bytes;
    let kept = if text.len() > max {
        let case = if opts.cell.is_empty() { format!("{} bytes", text.len()) } else { format!("{}: {} bytes", opts.cell, text.len()) };
        reading.note(warn::LABEL_TOO_LONG, &case);
        let mut end = max;
        while end > 0 && !text.is_char_boundary(end) {
            end -= 1;
        }
        text.get(..end).unwrap_or("")
    } else {
        text
    };
    reading.charge(Unit::LabelSteps, u64::try_from(kept.len()).unwrap_or(u64::MAX))?;
    Ok(kept)
}

/// The first text of the label between `$$` and `$$`, or between two backquotes (AsciiMath), delimiters included.
fn math_span(text: &str) -> Option<&str> {
    if let Some(open) = text.find("$$") {
        let from = open.saturating_add(2);
        if let Some(len) = text.get(from..).and_then(|rest| rest.find("$$")) {
            return text.get(open..from.saturating_add(len).saturating_add(2));
        }
    }
    let open = text.find('`')?;
    let from = open.saturating_add(1);
    let len = text.get(from..)?.find('`')?;
    text.get(open..from.saturating_add(len).saturating_add(1))
}

/// Counts the label in `drawio_math_shown_as_text` when the drawing's `math` is on and the label has text that would be typeset (S-R27).
fn note_math(label: &Label, opts: &Options<'_>, reading: &mut Reading<'_>) -> Result<(), DrawioError> {
    if !opts.math {
        return Ok(());
    }
    let text = label.text();
    reading.charge(Unit::LabelSteps, u64::try_from(text.len()).unwrap_or(u64::MAX))?;
    if let Some(span) = math_span(&text) {
        let case = if opts.cell.is_empty() { span.to_owned() } else { format!("{}: {span}", opts.cell) };
        reading.note(warn::MATH_SHOWN_AS_TEXT, &case);
    }
    Ok(())
}

/// Reads an HTML label (the cell's style holds `html=1`) into paragraphs of runs (S-R25): by its own tokenizer, with the budgets of the reader, and with nothing in it run or
/// fetched. A label past the cap of a label is cut and noted (`drawio_label_too_long`); an element that holds what DiaCraft does not show is dropped and counted
/// (`drawio_label_content_dropped`); a drawing with `math` on counts a label with text to typeset (`drawio_math_shown_as_text`).
///
/// An error is a refusal of the read's work (`drawio_too_complex`): no label is refused for what it holds.
pub fn read_html(text: &str, opts: &Options<'_>, reading: &mut Reading<'_>) -> Result<Label, DrawioError> {
    let text = bounded(text, opts, reading)?;
    let mut builder = Builder::new(reading, opts);
    builder.run(text)?;
    builder.finish_paragraph();
    builder.flush()?;
    let label = builder.into_label();
    note_math(&label, opts, reading)?;
    Ok(label)
}

/// Reads a plain label (the cell's style holds no `html=1`) as it stands (S-R26): its text, each line feed a line break, `<` and `&` and every other character themselves. The
/// cap of a label and the count of `drawio_math_shown_as_text` are as [`read_html`]'s.
pub fn read_plain(text: &str, opts: &Options<'_>, reading: &mut Reading<'_>) -> Result<Label, DrawioError> {
    let text = bounded(text, opts, reading)?;
    let mut builder = Builder::new(reading, opts);
    builder.keeps_end_break = true;
    builder.plain(text);
    builder.finish_paragraph();
    builder.flush()?;
    let label = builder.into_label();
    note_math(&label, opts, reading)?;
    Ok(label)
}
