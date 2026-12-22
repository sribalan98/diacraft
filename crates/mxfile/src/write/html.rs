//! A label of runs as draw.io's HTML (S-W4), built only of what draw.io writes and what this crate's reader reads back (S-R25): a
//! `div` for each paragraph (a `ul` of `li` for a run of bullets), a `span` for what a run's format differs in, `b`, `i`, `u`, `s`, `sub` and `sup`, and `br`.
//!
//! The HTML is what a cell's `value` holds before the attribute's own escaping ([`crate::write_file`], W-R10), so `<b>` is written `&lt;b&gt;` in the file.

use crate::read::decode::keep_char;
use crate::write::number;

/// A non-breaking space, which HTML does not fold away.
const NBSP: &str = "&nbsp;";

/// A tab is written as this many spaces (S-W4).
const TAB_SPACES: usize = 4;

/// A run's place above or below the line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Script {
    #[default]
    Normal,
    Sub,
    Super,
}

/// How a paragraph is aligned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
    Justify,
}

/// A run, with only what differs from the cell's own style keys set (S-W4).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Run {
    /// Its characters; `\n` is a line break inside the paragraph.
    pub text: String,
    pub font: Option<String>,
    pub size_px: Option<f64>,
    /// `#RRGGBB`.
    pub colour: Option<String>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub script: Script,
}

/// A paragraph: its alignment, whether it is a bullet, and its runs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Paragraph {
    /// Set only when it differs from the cell's `align`.
    pub align: Option<Align>,
    pub bullet: bool,
    pub runs: Vec<Run>,
}

/// The label's HTML (S-W4), before W-R10's escaping for the attribute.
pub fn html_label(paragraphs: &[Paragraph]) -> String {
    let mut out = String::new();
    let mut listed = false;
    for paragraph in paragraphs {
        if paragraph.bullet != listed {
            out.push_str(if paragraph.bullet { "<ul>" } else { "</ul>" });
            listed = paragraph.bullet;
        }
        let tag = if paragraph.bullet { "li" } else { "div" };
        out.push('<');
        out.push_str(tag);
        if let Some(align) = paragraph.align {
            out.push_str(" style=\"text-align:");
            out.push_str(match align {
                Align::Left => "left",
                Align::Center => "center",
                Align::Right => "right",
                Align::Justify => "justify",
            });
            out.push('"');
        }
        out.push('>');
        body(&mut out, &paragraph.runs);
        out.push_str("</");
        out.push_str(tag);
        out.push('>');
    }
    if listed {
        out.push_str("</ul>");
    }
    out
}

/// The inside of a paragraph: its runs, and `br` for one with no characters, so that it keeps its line.
fn body(out: &mut String, runs: &[Run]) {
    // The characters each run shows: line ends as one `\n`, a return that ends one run and the line feed that starts the next too, and none that XML cannot hold.
    let mut after_return = false;
    let texts: Vec<(&Run, String)> = runs
        .iter()
        .map(|run| {
            let own = run.text.strip_prefix('\n').filter(|_| after_return).unwrap_or(&run.text);
            if !run.text.is_empty() {
                after_return = run.text.ends_with('\r');
            }
            (run, own.replace("\r\n", "\n").replace('\r', "\n").chars().filter(|c| keep_char(*c)).collect::<String>())
        })
        .filter(|(_, text)| !text.is_empty())
        .collect();
    // The paragraph's characters, one after another through its runs, so that a space can look at what follows it.
    let all: Vec<char> = texts.iter().flat_map(|(_, text)| text.chars()).collect();
    if all.is_empty() {
        out.push_str("<br>");
        return;
    }
    let mut place = 0usize;
    // Whether HTML would fold a space away here: at the paragraph's start, after white space and after a line break.
    let mut folds = true;
    for (run, text) in &texts {
        let close = open_run(out, run);
        for c in text.chars() {
            place = place.saturating_add(1);
            match c {
                '\n' => out.push_str("<br>"),
                // Folded too before a line break and at the paragraph's end.
                ' ' => out.push_str(if folds || all.get(place).is_none_or(|next| *next == '\n') { NBSP } else { " " }),
                '\t' => (0..TAB_SPACES).for_each(|_| out.push_str(NBSP)),
                c => escape_html(out, c),
            }
            folds = matches!(c, ' ' | '\t' | '\n');
        }
        for tag in close.iter().rev() {
            out.push_str("</");
            out.push_str(tag);
            out.push('>');
        }
    }
    // A `br` at the end of a block makes no line of its own (a browser's rule, S-R25), so a text that ends in a line break takes a second.
    if all.last() == Some(&'\n') {
        out.push_str("<br>");
    }
}

/// Writes the tags that open `run` (a `span` of what differs, then `b`, `i`, `u`, `s`, then `sub` or `sup` innermost) and gives the names to close, outermost first.
fn open_run(out: &mut String, run: &Run) -> Vec<&'static str> {
    let mut close = Vec::new();
    let mut style: Vec<String> = Vec::new();
    if let Some(font) = &run.font {
        // S-W4: the name with `;`, `"`, `,`, `<` and `>` left out, and no quotes. `'` and `\` are left out too: with no quotes around the name, an apostrophe opens a CSS string
        // and a backslash escapes what follows it, and either takes the size and the colour with it.
        let name: String =
            font.chars().filter(|c| !matches!(c, ';' | '"' | '\'' | '\\' | ',' | '<' | '>') && !c.is_control() && keep_char(*c)).collect();
        if !name.trim().is_empty() {
            let mut escaped = String::new();
            name.chars().for_each(|c| escape_html(&mut escaped, c));
            style.push(format!("font-family:{escaped}"));
        }
    }
    if let Some(size) = run.size_px
        && size.is_finite()
        && size > 0.0
    {
        style.push(format!("font-size:{}px", number(size)));
    }
    if let Some(colour) = &run.colour
        && colour.strip_prefix('#').is_some_and(|hex| hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
    {
        style.push(format!("color:{colour}"));
    }
    if !style.is_empty() {
        out.push_str("<span style=\"");
        out.push_str(&style.join(";"));
        out.push_str("\">");
        close.push("span");
    }
    let script = match run.script {
        Script::Normal => None,
        Script::Sub => Some("sub"),
        Script::Super => Some("sup"),
    };
    let flags = [(run.bold, "b"), (run.italic, "i"), (run.underline, "u"), (run.strike, "s")];
    for tag in flags.into_iter().filter_map(|(on, tag)| on.then_some(tag)).chain(script) {
        out.push('<');
        out.push_str(tag);
        out.push('>');
        close.push(tag);
    }
    close
}

/// `c` as HTML text.
fn escape_html(out: &mut String, c: char) {
    match c {
        '&' => out.push_str("&amp;"),
        '<' => out.push_str("&lt;"),
        '>' => out.push_str("&gt;"),
        c => out.push(c),
    }
}

/// A plain label's text with `%` doubled and each placeholder kept, for a label with placeholders on:
/// `parts` are text (`Ok`) or a placeholder name (`Err`), joined as `%name%`.
pub fn placeholder_text(parts: &[Result<String, String>]) -> String {
    let mut out = String::new();
    for part in parts {
        match part {
            Ok(text) => out.push_str(&text.replace('%', "%%")),
            Err(name) => {
                out.push('%');
                out.push_str(name);
                out.push('%');
            }
        }
    }
    out
}
