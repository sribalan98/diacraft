//! The terminal: whether the help and the messages are coloured, how wide the page is, and the streams they are written to.
//!
//! Colour is for people and never for programs. Only the help page (standard output) and the words that tell a person a command failed or
//! was mistyped (standard error) carry it: the JSON answers, the MCP stream and the exit statuses are the same bytes under every switch,
//! which the tests check. [`colours`] holds the rules. Each stream is judged on its own, so a person who sends the JSON to a file still sees
//! the failures in colour, and the page is wrapped only when standard output is a terminal.
//!
//! The streams are `anstream`'s: with colour on, a Windows console is put in the mode that reads the codes (an old console gets its own
//! calls), and with colour off every escape is stripped on the way out, so a message can never reach a terminal holding one.

mod palette;
mod stream;
mod when;

pub use palette::Palette;
pub use stream::Stream;
pub use when::When;

use std::io::{self, Write};

use anstream::AutoStream;
use anstyle::Style;

/// The widest the page is wrapped to, however wide the terminal: a line much longer than this is hard to read.
const WIDEST: usize = 120;
/// The narrowest it is wrapped to: below this a line cannot hold a few words, and the terminal wraps what is left.
const NARROWEST: usize = 40;

/// Whether to colour, by the first rule that matches. `--color always` colours and `--color never` does not, whatever the environment says.
/// With `auto` (the default): `NO_COLOR` set and not empty is plain; then `CLICOLOR_FORCE` set, not empty and not `0` colours, even a pipe;
/// then `CLICOLOR=0` is plain; then a stream colours only when it is a terminal and `TERM` is neither empty nor `dumb` (a Windows console has
/// no `TERM` and is fine without one). `var` reads an environment variable (`None`: not set, or not text).
pub fn colours(when: When, var: &dyn Fn(&str) -> Option<String>, is_terminal: bool) -> bool {
    match when {
        When::Always => return true,
        When::Never => return false,
        When::Auto => {}
    }
    // A variable that is set to nothing is not set.
    let set = |name: &str| var(name).filter(|value| !value.is_empty());
    if set("NO_COLOR").is_some() {
        return false;
    }
    if set("CLICOLOR_FORCE").is_some_and(|value| value != "0") {
        return true;
    }
    if set("CLICOLOR").is_some_and(|value| value == "0") {
        return false;
    }
    is_terminal && term_allows(set("TERM"))
}

/// Whether the terminal named by `TERM` takes colour: any but `dumb`; none named is a Windows console's case only.
fn term_allows(term: Option<String>) -> bool {
    match term {
        Some(term) => term != "dumb",
        None => cfg!(windows),
    }
}

/// [`colours`] for `stream` in this process's environment.
pub fn colours_for(when: When, stream: Stream) -> bool {
    colours(when, &|name| std::env::var(name).ok(), stream.is_terminal())
}

/// The width the help page is wrapped to on `stream`: the terminal's, kept between [`NARROWEST`] and [`WIDEST`]; `None` for what is not a terminal, which is not wrapped.
pub fn page_width(stream: Stream) -> Option<usize> {
    clamp_width(stream.columns())
}

/// The width the page is wrapped to for a terminal of `columns`: kept between [`NARROWEST`] and [`WIDEST`].
fn clamp_width(columns: Option<usize>) -> Option<usize> {
    columns.map(|columns| columns.clamp(NARROWEST, WIDEST))
}

/// Writes `text` to `stream`, in colour or with every escape stripped, ignoring failure: these streams are for people, and a closed one has nobody left. Not `print!`, which
/// panics when its stream is closed.
pub fn write_to(stream: Stream, colour: bool, text: &str) {
    let choice = if colour { anstream::ColorChoice::Always } else { anstream::ColorChoice::Never };
    // Ignoring is right: a reader that went away (`| head`) has nobody to tell.
    let _ = match stream {
        Stream::Out => put(AutoStream::new(io::stdout().lock(), choice), text),
        Stream::Err => put(AutoStream::new(io::stderr().lock(), choice), text),
    };
}

fn put(mut out: impl Write, text: &str) -> io::Result<()> {
    out.write_all(text.as_bytes())?;
    out.flush()
}

/// `text` in `style` when `colour`, else as it is.
pub fn paint(colour: bool, style: Style, text: &str) -> String {
    if colour { format!("{style}{text}{style:#}") } else { text.to_owned() }
}

/// A message for a person on standard error, `diacraft-cli: TEXT`: the program's name in the error colour when `colour`. The words are the same either way.
pub fn message(colour: bool, text: &str) -> String {
    format!("{} {text}\n", paint(colour, Palette::ERROR, "diacraft-cli:"))
}

#[cfg(test)]
#[path = "../../../unit-tests/apps/diacraft-cli/src/term/tests.rs"]
mod tests;
