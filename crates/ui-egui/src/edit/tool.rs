//! The tool the pointer works with (Home, Tools).

/// The tool the pointer works with (Home, Tools).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tool {
    /// Select, move and resize.
    #[default]
    Pointer,
    /// Drag from one shape to another to join them. **Assumed (from the spec's text): it stays on until the Pointer Tool or Esc.**
    Connector,
    /// A click or a drag on bare page makes a box of text; a click on a shape types into that shape ("Text tool and text
    /// boxes"). **Assumed (no specification says): the tool is used up by the box it opens, and the Pointer Tool is back while the person types.**
    Text,
    /// Insert, Text Box, Vertical Text Box: the Text tool for a box whose words run down it. **Ours (the spec
    /// says nothing of a click on a shape): it types into the shape as the Text tool does and leaves the way its text runs.** Used up
    /// by the box it opens, as the Text tool is.
    VerticalText,
    /// Moves, resizes and turns the text block of the one shape selected, apart from the shape. Stays on
    /// until the Pointer Tool or Esc, as the Connector tool does.
    TextBlock,
    /// One of the six drawing tools (Home, Tools, Drawing Tools; `draw.rs`): a drag draws a shape. Stays on until the Pointer Tool or Esc, as the Connector tool does.
    Draw(diacraft_engine::draw::pen::Tool),
    /// Home, Editing, Select, Area Select (`region.rs`): the next drag draws a net, even from a press on a shape. **Assumed (the page says "the next drag"): one drag uses it up and the
    /// Pointer Tool is back**; a click with no drag leaves it on.
    AreaSelect,
    /// Home, Editing, Select, Lasso Select (and the Draw tab's): the next drag draws a freeform loop, and the shapes inside it are selected; used up by one drag as Area Select is.
    Lasso,
}

impl Tool {
    /// The tool's name in the window's state and commands.
    pub const fn name(self) -> &'static str {
        match self {
            Tool::Pointer => "pointer",
            Tool::Connector => "connector",
            Tool::Text => "text",
            Tool::VerticalText => "vertical_text",
            Tool::TextBlock => "text_block",
            Tool::Draw(tool) => tool.name(),
            Tool::AreaSelect => "area_select",
            Tool::Lasso => "lasso_select",
        }
    }
}
