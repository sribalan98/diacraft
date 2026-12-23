//! What the specs record of a master besides its points, handles and locks: its text, its line and fill, its layout cells, its layer and how its menu rows show. The family's
//! finisher (`draw.rs`) writes these on the master's shape; `facts.rs` holds the table.

/// What kind of thing a master is (each spec's M4): its drawing and its drop follow it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::stencil) enum Structure {
    /// A shape of one piece.
    Shape,
    /// A list that keeps its items in order (a classifier, an entity, the alternative fragment).
    List,
    /// A container that holds the shapes put inside it.
    Container,
    /// A callout that can be tied to another shape.
    Callout,
    /// A group of members.
    Group,
    /// A one-dimensional shape: a connector or a line.
    Line,
}

/// How a row of the shape's `Actions` section shows (M11): in a flyout, after a divider.
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil) struct Menu {
    pub row: &'static str,
    pub flyout: bool,
    pub group: bool,
    /// The formula the row's tick follows: the cell its toggle turns over.
    pub tick: Option<&'static str>,
}

/// What the specs record of a master's text, line and fill, layout cells, layer and menu (M6, M12 to M14, M11).
#[expect(
    dead_code,
    reason = "a transcription of the specs: the dress writes the text and the style from its own table, and the family's tests hold both to this one"
)]
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil) struct Look {
    pub id: &'static str,
    /// The id the spec gives the master, which a master of the first batches that keeps its own id is found by too.
    pub spec_id: &'static str,
    pub stencil: &'static str,
    pub structure: Structure,
    /// The text on drop.
    pub text: Option<&'static str>,
    /// The text on drop is, or ends with, a field (a value the shape computes).
    pub field: bool,
    pub text_pt: f64,
    /// `HorzAlign` (0 left, 1 centred) and `VerticalAlign` (0 top, 1 middle, 2 bottom).
    pub align: (u8, u8),
    /// The text block as shares of the box: the pin's x and y, the width and the height.
    pub block: Option<(f64, f64, f64, f64)>,
    /// Left, right, top and bottom margins, in points.
    pub margins_pt: Option<(f64, f64, f64, f64)>,
    pub lock_text: bool,
    pub hide_text: bool,
    pub line_pt: f64,
    pub pattern: u8,
    /// The line ends at the begin and at the end (numbers).
    pub ends: (u8, u8),
    pub fill_pattern: u8,
    pub rounding_in: f64,
    /// Colours as the spec writes them: `#RRGGBB`, or a colour index.
    pub line_color: Option<&'static str>,
    pub fill: Option<&'static str>,
    pub fill_bkgnd: Option<&'static str>,
    pub char_color: Option<&'static str>,
    pub obj_type: u8,
    pub glue_type: u8,
    pub route_style: u8,
    pub layer: Option<&'static str>,
    pub menu: &'static [Menu],
}
