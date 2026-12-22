//! A window dialog that a menu item, or a drop a person makes, asks for.

/// A window dialog that a menu item, or a drop a person makes, asks for. It writes nothing: the window opens it, and a program uses the command the dialog sends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialog {
    /// The card that asks for Shape Data values, for these rows; none for the rows marked Ask.
    ShapeData(&'static [&'static str]),
    /// The Format Shape pane, where the line ends are.
    LineEnds,
    /// A family's own dialog, by the name the window's table of openers knows.
    Own(&'static str),
}

impl Dialog {
    /// The word `shape.run_action` answers under `opens`.
    pub fn word(self) -> &'static str {
        match self {
            Dialog::ShapeData(_) => "ask_shape_data",
            Dialog::LineEnds => "line_ends",
            Dialog::Own(name) => name,
        }
    }
}
