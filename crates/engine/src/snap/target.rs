//! What a hit snapped to.

/// What a hit snapped to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Ruler,
    Grid,
    Guide,
    /// The edge or the middle of another shape's alignment box.
    Alignment,
    /// A margin of the page (the dynamic grid).
    PageMargin,
    /// A gap equal to another (the dynamic grid): the subject sits as far from a shape as that shape does from another.
    Spacing,
    ConnectionPoint,
    Vertex,
    Handle,
    Outline,
    Intersection,
    /// A width or height equal to another shape's (a resize, row 6): the box was pulled to a length another shape has.
    Size,
    /// An angle equal to another shape's (a turn, row 7).
    Angle,
    /// A whole number of the rotation handle's steps (a turn).
    AngleStep,
    /// A shape extension line, or a curve run on from its end.
    Extension,
    /// A place of the shape extension options: an end or the middle of a segment, the centre of an ellipse.
    ExtensionPoint,
}

impl Target {
    /// The word a command gives it (`snap.at`, the `snap` result of the editing commands).
    pub fn name(self) -> &'static str {
        match self {
            Target::Ruler => "ruler",
            Target::Grid => "grid",
            Target::Guide => "guide",
            Target::Alignment => "alignment",
            Target::PageMargin => "page_margin",
            Target::Spacing => "spacing",
            Target::ConnectionPoint => "connection_point",
            Target::Vertex => "vertex",
            Target::Handle => "handle",
            Target::Outline => "outline",
            Target::Intersection => "intersection",
            Target::Size => "size",
            Target::Angle => "angle",
            Target::AngleStep => "angle_step",
            Target::Extension => "extension",
            Target::ExtensionPoint => "extension_point",
        }
    }
}
