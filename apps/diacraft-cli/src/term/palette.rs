//! What is shown in the help and the messages: headings, the names a person types, the places they fill in, and a failure.

use anstyle::{AnsiColor, Color, Style};

/// What is shown in the help and the messages: headings, the names a person types, the places they fill in, and a failure.
pub struct Palette;

impl Palette {
    pub const HEADING: Style = Style::new().bold().fg_color(Some(Color::Ansi(AnsiColor::Green)));
    pub const LITERAL: Style = Style::new().bold().fg_color(Some(Color::Ansi(AnsiColor::Cyan)));
    pub const PLACEHOLDER: Style = Style::new().fg_color(Some(Color::Ansi(AnsiColor::Cyan)));
    pub const ERROR: Style = Style::new().bold().fg_color(Some(Color::Ansi(AnsiColor::Red)));
}

#[cfg(test)]
#[path = "../../../../unit-tests/apps/diacraft-cli/src/term/palette/tests.rs"]
mod tests;
