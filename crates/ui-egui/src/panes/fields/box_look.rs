//! How a box of a pane looks when it is not the one-line number box the panes mostly have (`DiacraftApp::pane_box`).

use crate::panes::measure::MAX_CHARS;

/// How a box of a pane looks when it is not the one-line number box the panes mostly have (`DiacraftApp::pane_box`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct BoxLook<'a> {
    /// `Some(rows)`: a box of several lines, `rows` tall, in which Enter is a line break (the value is sent when the box lets go of the focus). `None`: one line, ended by Enter.
    pub rows: Option<usize>,
    /// Ghost text shown while the box is empty.
    pub hint: Option<&'a str>,
    /// The most characters the box takes, typed or pasted.
    pub limit: usize,
    /// The caller draws the label above the box and the box takes the width of the pane.
    pub stacked: bool,
    /// The label in front breaks onto more lines ([`label_column_lines`](crate::panes::fields::label_column_lines)).
    pub label_lines: bool,
}

impl BoxLook<'static> {
    /// The common box: one line, no ghost text, the pane's usual limit, its label in front.
    pub(crate) const LINE: BoxLook<'static> = BoxLook { rows: None, hint: None, limit: MAX_CHARS, stacked: false, label_lines: false };
}
